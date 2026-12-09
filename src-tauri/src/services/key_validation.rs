//! OpenPGP checks for the keys Background asks Rust to store.
//!
//! Rust holds no OpenPGP library. These checks read only the primary key
//! packet of an armored block: enough to tell whether two blocks carry the
//! same primary key, and whether a private key is protected by a passphrase.
//! They verify no signature and decrypt nothing.

use base64::Engine as _;
use thiserror::Error;
use zeroize::Zeroizing;

/// Largest armored block accepted, far above the size of any account key.
const MAX_ARMORED_LENGTH: usize = 256 * 1024;

/// The kind of an armored key block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmorKind {
    PublicKey,
    PrivateKey,
}

impl ArmorKind {
    fn label(self) -> &'static str {
        match self {
            Self::PublicKey => "PUBLIC KEY BLOCK",
            Self::PrivateKey => "PRIVATE KEY BLOCK",
        }
    }

    /// The tag of the packet a block of this kind starts with.
    fn packet_tag(self) -> u8 {
        match self {
            Self::PublicKey => 6,
            Self::PrivateKey => 5,
        }
    }

    fn packet_name(self) -> &'static str {
        match self {
            Self::PublicKey => "public key",
            Self::PrivateKey => "secret key",
        }
    }
}

/// Why a key block was refused.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum KeyCheckError {
    #[error("the armored block is larger than {MAX_ARMORED_LENGTH} bytes")]
    TooLarge,
    #[error("not an armored OpenPGP {0}")]
    NotArmored(&'static str),
    #[error("the armored block is not valid base64")]
    InvalidBase64,
    #[error("malformed OpenPGP packet: {0}")]
    MalformedPacket(&'static str),
    #[error("the block does not start with a {0} packet")]
    UnexpectedPacket(&'static str),
    #[error("unsupported key version {0}")]
    UnsupportedVersion(u8),
    #[error("unsupported public key algorithm {0}")]
    UnsupportedAlgorithm(u8),
    #[error("the private key is not protected by a passphrase")]
    NotEncrypted,
    #[error("the private key is not the key of the account")]
    DifferentKey,
}

/// The primary key of a key block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimaryKey {
    /// The public part of the primary key packet: version, creation time,
    /// algorithm and key material. It is what the fingerprint is computed
    /// over, so two blocks hold the same primary key when these bytes match.
    pub public_part: Vec<u8>,
    /// Whether the secret part is protected by a passphrase. Always false for
    /// a public key.
    pub is_encrypted: bool,
}

/// Read the primary key of an armored key block.
pub fn primary_key(armored: &str, kind: ArmorKind) -> Result<PrimaryKey, KeyCheckError> {
    let bytes = dearmor(armored, kind)?;
    let packet = first_packet(&bytes)?;
    if packet.tag != kind.packet_tag() {
        return Err(KeyCheckError::UnexpectedPacket(kind.packet_name()));
    }

    let public_length = public_part_length(packet.body)?;
    let public_part = packet.body[..public_length].to_vec();
    let is_encrypted = match kind {
        ArmorKind::PublicKey => false,
        ArmorKind::PrivateKey => {
            // The secret part starts with the S2K usage octet: 0 means the
            // secret key material follows in the clear.
            let s2k_usage = *packet
                .body
                .get(public_length)
                .ok_or(KeyCheckError::MalformedPacket("missing secret key part"))?;
            s2k_usage != 0
        }
    };

    Ok(PrimaryKey { public_part, is_encrypted })
}

/// Check that a private key may replace the private key of the account.
///
/// A rotation changes the passphrase of the key, not the key: the new block
/// must hold the primary key the account is known by, and that key must
/// still be protected by a passphrase.
pub fn check_rotated_private_key(
    private_armored: &str,
    account_public_armored: &str,
) -> Result<(), KeyCheckError> {
    let private_key = primary_key(private_armored, ArmorKind::PrivateKey)?;
    let account_key = primary_key(account_public_armored, ArmorKind::PublicKey)?;
    if private_key.public_part != account_key.public_part {
        return Err(KeyCheckError::DifferentKey);
    }
    if !private_key.is_encrypted {
        return Err(KeyCheckError::NotEncrypted);
    }
    Ok(())
}

/// Decode the base64 body of an armored block of the given kind.
///
/// Armor headers and the CRC-24 checksum line are skipped; the checksum is
/// not verified. The decoded bytes may hold secret key material, so they are
/// wiped when dropped.
pub fn dearmor(armored: &str, kind: ArmorKind) -> Result<Zeroizing<Vec<u8>>, KeyCheckError> {
    if armored.len() > MAX_ARMORED_LENGTH {
        return Err(KeyCheckError::TooLarge);
    }

    let begin = format!("-----BEGIN PGP {}-----", kind.label());
    let end = format!("-----END PGP {}-----", kind.label());
    let mut lines = armored.lines().map(str::trim);
    if !lines.by_ref().any(|line| line == begin) {
        return Err(KeyCheckError::NotArmored(kind.label()));
    }

    let mut body = Zeroizing::new(String::new());
    let mut in_headers = true;
    let mut has_ended = false;
    for line in lines {
        if line == end {
            has_ended = true;
            break;
        }
        if in_headers {
            if line.is_empty() {
                in_headers = false;
                continue;
            }
            // An armor header such as "Version: …"; base64 has no colon.
            if line.contains(':') {
                continue;
            }
            // No header and no blank line: the body starts here.
            in_headers = false;
        }
        // The CRC-24 checksum; a base64 line never starts with '='.
        if line.starts_with('=') {
            continue;
        }
        body.push_str(line);
    }
    if !has_ended {
        return Err(KeyCheckError::NotArmored(kind.label()));
    }

    base64::engine::general_purpose::STANDARD
        .decode(body.as_bytes())
        .map(Zeroizing::new)
        .map_err(|_error| KeyCheckError::InvalidBase64)
}

/// An OpenPGP packet: its tag and its body.
struct Packet<'a> {
    tag: u8,
    body: &'a [u8],
}

/// Read the first packet of a binary key block.
fn first_packet(bytes: &[u8]) -> Result<Packet<'_>, KeyCheckError> {
    let (&header, rest) = bytes
        .split_first()
        .ok_or(KeyCheckError::MalformedPacket("empty block"))?;
    if header & 0x80 == 0 {
        return Err(KeyCheckError::MalformedPacket("not a packet header"));
    }

    let (tag, length, rest) = if header & 0x40 != 0 {
        let (length, rest) = new_format_length(rest)?;
        (header & 0x3f, length, rest)
    } else {
        let (length, rest) = old_format_length(header & 0x03, rest)?;
        ((header >> 2) & 0x0f, length, rest)
    };

    let body = rest
        .get(..length)
        .ok_or(KeyCheckError::MalformedPacket("truncated packet"))?;
    Ok(Packet { tag, body })
}

/// The body length of a new format packet, and what follows it.
fn new_format_length(bytes: &[u8]) -> Result<(usize, &[u8]), KeyCheckError> {
    match bytes {
        [first, rest @ ..] if *first < 192 => Ok((usize::from(*first), rest)),
        [first, second, rest @ ..] if *first < 224 => {
            Ok((((usize::from(*first) - 192) << 8) + usize::from(*second) + 192, rest))
        }
        [255, first, second, third, fourth, rest @ ..] => {
            Ok((u32::from_be_bytes([*first, *second, *third, *fourth]) as usize, rest))
        }
        [first, ..] if *first >= 224 && *first < 255 => {
            Err(KeyCheckError::MalformedPacket("partial length in a key packet"))
        }
        _ => Err(KeyCheckError::MalformedPacket("truncated packet length")),
    }
}

/// The body length of an old format packet, and what follows it.
fn old_format_length(length_type: u8, bytes: &[u8]) -> Result<(usize, &[u8]), KeyCheckError> {
    let truncated = KeyCheckError::MalformedPacket("truncated packet length");
    match (length_type, bytes) {
        (0, [first, rest @ ..]) => Ok((usize::from(*first), rest)),
        (1, [first, second, rest @ ..]) => Ok((usize::from(u16::from_be_bytes([*first, *second])), rest)),
        (2, [first, second, third, fourth, rest @ ..]) => {
            Ok((u32::from_be_bytes([*first, *second, *third, *fourth]) as usize, rest))
        }
        (3, _) => Err(KeyCheckError::MalformedPacket("indeterminate length in a key packet")),
        _ => Err(truncated),
    }
}

/// The length of the public part at the start of a key packet body.
fn public_part_length(body: &[u8]) -> Result<usize, KeyCheckError> {
    let truncated = KeyCheckError::MalformedPacket("truncated key packet");
    let version = *body.first().ok_or(KeyCheckError::MalformedPacket("empty key packet"))?;
    match version {
        // Version, creation time, algorithm, then key material whose layout
        // depends on the algorithm.
        4 => {
            let algorithm = *body.get(5).ok_or(truncated)?;
            let mut reader = Reader { bytes: body, offset: 6 };
            match algorithm {
                // RSA: n, e.
                1..=3 => reader.skip_mpis(2)?,
                // Elgamal: p, g, y.
                16 => reader.skip_mpis(3)?,
                // DSA: p, q, g, y.
                17 => reader.skip_mpis(4)?,
                // ECDH: curve, point, KDF parameters.
                18 => {
                    reader.skip_curve_oid()?;
                    reader.skip_mpis(1)?;
                    reader.skip_length_prefixed()?;
                }
                // ECDSA and legacy EdDSA: curve, point.
                19 | 22 => {
                    reader.skip_curve_oid()?;
                    reader.skip_mpis(1)?;
                }
                // X25519 and Ed25519: a native 32-octet key.
                25 | 27 => reader.skip(32)?,
                // X448: 56 octets. Ed448: 57 octets.
                26 => reader.skip(56)?,
                28 => reader.skip(57)?,
                other => return Err(KeyCheckError::UnsupportedAlgorithm(other)),
            }
            Ok(reader.offset)
        }
        // Version, creation time, algorithm, and the length of the key
        // material in four octets: no need to know the algorithm.
        5 | 6 => {
            let count_bytes: [u8; 4] = body
                .get(6..10)
                .and_then(|slice| slice.try_into().ok())
                .ok_or(truncated)?;
            let end = 10_usize
                .checked_add(u32::from_be_bytes(count_bytes) as usize)
                .filter(|end| *end <= body.len())
                .ok_or(KeyCheckError::MalformedPacket("truncated key material"))?;
            Ok(end)
        }
        other => Err(KeyCheckError::UnsupportedVersion(other)),
    }
}

/// Walks through the key material of a version 4 key packet.
struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl Reader<'_> {
    fn skip(&mut self, count: usize) -> Result<(), KeyCheckError> {
        self.offset = self
            .offset
            .checked_add(count)
            .filter(|end| *end <= self.bytes.len())
            .ok_or(KeyCheckError::MalformedPacket("truncated key material"))?;
        Ok(())
    }

    fn read_byte(&mut self) -> Result<u8, KeyCheckError> {
        let byte = *self
            .bytes
            .get(self.offset)
            .ok_or(KeyCheckError::MalformedPacket("truncated key material"))?;
        self.offset += 1;
        Ok(byte)
    }

    /// Skip multiprecision integers: a two-octet bit count, then the octets.
    fn skip_mpis(&mut self, count: usize) -> Result<(), KeyCheckError> {
        for _mpi in 0..count {
            let high = self.read_byte()?;
            let low = self.read_byte()?;
            let bits = usize::from(u16::from_be_bytes([high, low]));
            self.skip(bits.div_ceil(8))?;
        }
        Ok(())
    }

    /// Skip a curve OID: a one-octet length, then the OID.
    fn skip_curve_oid(&mut self) -> Result<(), KeyCheckError> {
        let length = self.read_byte()?;
        if length == 0 || length == 0xff {
            return Err(KeyCheckError::MalformedPacket("reserved curve OID length"));
        }
        self.skip(usize::from(length))
    }

    /// Skip a field made of a one-octet length and that many octets.
    fn skip_length_prefixed(&mut self) -> Result<(), KeyCheckError> {
        let length = self.read_byte()?;
        self.skip(usize::from(length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An MPI holding these octets, the first one not zero.
    fn mpi(octets: &[u8]) -> Vec<u8> {
        let bits = octets.len() * 8 - octets[0].leading_zeros() as usize;
        let mut encoded = (bits as u16).to_be_bytes().to_vec();
        encoded.extend_from_slice(octets);
        encoded
    }

    /// The public part of a version 4 RSA key.
    fn rsa_public_part(modulus_octet: u8) -> Vec<u8> {
        let mut public_part = vec![4, 0x66, 0x00, 0x00, 0x00, 1];
        public_part.extend(mpi(&[modulus_octet; 64]));
        public_part.extend(mpi(&[0x01, 0x00, 0x01]));
        public_part
    }

    /// The public part of a version 4 legacy EdDSA key on Ed25519.
    fn eddsa_public_part() -> Vec<u8> {
        let mut public_part = vec![4, 0x66, 0x00, 0x00, 0x00, 22];
        public_part.extend([9, 0x2b, 0x06, 0x01, 0x04, 0x01, 0xda, 0x47, 0x0f, 0x01]);
        let mut point = vec![0x40];
        point.extend([0x11; 32]);
        public_part.extend(mpi(&point));
        public_part
    }

    /// A new format packet.
    fn packet(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut packet = vec![0xc0 | tag];
        if body.len() < 192 {
            packet.push(body.len() as u8);
        } else {
            let length = body.len() - 192;
            packet.push((length >> 8) as u8 + 192);
            packet.push((length & 0xff) as u8);
        }
        packet.extend_from_slice(body);
        packet
    }

    fn secret_key_packet(public_part: &[u8], s2k_usage: u8) -> Vec<u8> {
        let mut body = public_part.to_vec();
        body.push(s2k_usage);
        body.extend([0xaa; 24]);
        packet(5, &body)
    }

    fn armor(kind: ArmorKind, bytes: &[u8]) -> String {
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        let lines: Vec<&str> = encoded
            .as_bytes()
            .chunks(64)
            .map(|chunk| std::str::from_utf8(chunk).unwrap())
            .collect();
        format!(
            "-----BEGIN PGP {label}-----\nComment: test key\n\n{body}\n=AbCd\n-----END PGP {label}-----\n",
            label = kind.label(),
            body = lines.join("\n")
        )
    }

    #[test]
    fn test_reads_an_encrypted_rsa_private_key() {
        let armored = armor(ArmorKind::PrivateKey, &secret_key_packet(&rsa_public_part(0xc1), 254));

        let key = primary_key(&armored, ArmorKind::PrivateKey).unwrap();

        assert_eq!(key.public_part, rsa_public_part(0xc1));
        assert!(key.is_encrypted);
    }

    #[test]
    fn test_reads_an_unencrypted_private_key() {
        let armored = armor(ArmorKind::PrivateKey, &secret_key_packet(&rsa_public_part(0xc1), 0));

        assert!(!primary_key(&armored, ArmorKind::PrivateKey).unwrap().is_encrypted);
    }

    #[test]
    fn test_reads_a_public_key() {
        let armored = armor(ArmorKind::PublicKey, &packet(6, &eddsa_public_part()));

        let key = primary_key(&armored, ArmorKind::PublicKey).unwrap();

        assert_eq!(key.public_part, eddsa_public_part());
        assert!(!key.is_encrypted);
    }

    #[test]
    fn test_reads_an_old_format_packet() {
        let public_part = rsa_public_part(0xc1);
        let mut bytes = vec![0x99];
        bytes.extend((public_part.len() as u16).to_be_bytes());
        bytes.extend(&public_part);

        let key = primary_key(&armor(ArmorKind::PublicKey, &bytes), ArmorKind::PublicKey).unwrap();

        assert_eq!(key.public_part, public_part);
    }

    #[test]
    fn test_reads_a_two_octet_new_format_length() {
        let mut public_part = vec![4, 0x66, 0x00, 0x00, 0x00, 1];
        public_part.extend(mpi(&[0xc1; 256]));
        public_part.extend(mpi(&[0x01, 0x00, 0x01]));

        let key = primary_key(&armor(ArmorKind::PublicKey, &packet(6, &public_part)), ArmorKind::PublicKey)
            .unwrap();

        assert_eq!(key.public_part, public_part);
    }

    #[test]
    fn test_reads_a_version_6_key_without_knowing_its_algorithm() {
        let mut public_part = vec![6, 0x66, 0x00, 0x00, 0x00, 30, 0x00, 0x00, 0x00, 0x05];
        public_part.extend([0x22; 5]);
        let armored = armor(ArmorKind::PrivateKey, &secret_key_packet(&public_part, 253));

        let key = primary_key(&armored, ArmorKind::PrivateKey).unwrap();

        assert_eq!(key.public_part, public_part);
        assert!(key.is_encrypted);
    }

    #[test]
    fn test_accepts_crlf_line_endings_and_no_armor_header() {
        let bytes = packet(6, &rsa_public_part(0xc1));
        let armored = armor(ArmorKind::PublicKey, &bytes)
            .replace("Comment: test key\n\n", "")
            .replace('\n', "\r\n");

        assert!(primary_key(&armored, ArmorKind::PublicKey).is_ok());
    }

    #[test]
    fn test_refuses_a_block_of_the_other_kind() {
        let armored = armor(ArmorKind::PublicKey, &packet(6, &rsa_public_part(0xc1)));

        assert_eq!(
            primary_key(&armored, ArmorKind::PrivateKey),
            Err(KeyCheckError::NotArmored("PRIVATE KEY BLOCK"))
        );
    }

    #[test]
    fn test_refuses_a_public_key_packet_in_a_private_key_block() {
        let armored = armor(ArmorKind::PrivateKey, &packet(6, &rsa_public_part(0xc1)));

        assert_eq!(
            primary_key(&armored, ArmorKind::PrivateKey),
            Err(KeyCheckError::UnexpectedPacket("secret key"))
        );
    }

    #[test]
    fn test_refuses_a_block_without_end() {
        let armored = armor(ArmorKind::PublicKey, &packet(6, &rsa_public_part(0xc1)));
        let truncated = armored.replace("-----END PGP PUBLIC KEY BLOCK-----", "");

        assert_eq!(
            primary_key(&truncated, ArmorKind::PublicKey),
            Err(KeyCheckError::NotArmored("PUBLIC KEY BLOCK"))
        );
    }

    #[test]
    fn test_refuses_invalid_base64() {
        let armored = "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\n!!!!\n-----END PGP PUBLIC KEY BLOCK-----\n";

        assert_eq!(
            primary_key(armored, ArmorKind::PublicKey),
            Err(KeyCheckError::InvalidBase64)
        );
    }

    #[test]
    fn test_refuses_a_truncated_packet() {
        let mut bytes = packet(6, &rsa_public_part(0xc1));
        bytes.truncate(bytes.len() - 10);

        assert_eq!(
            primary_key(&armor(ArmorKind::PublicKey, &bytes), ArmorKind::PublicKey),
            Err(KeyCheckError::MalformedPacket("truncated packet"))
        );
    }

    #[test]
    fn test_refuses_truncated_key_material() {
        let mut public_part = rsa_public_part(0xc1);
        public_part.truncate(public_part.len() - 2);

        assert_eq!(
            primary_key(&armor(ArmorKind::PublicKey, &packet(6, &public_part)), ArmorKind::PublicKey),
            Err(KeyCheckError::MalformedPacket("truncated key material"))
        );
    }

    #[test]
    fn test_refuses_a_partial_length() {
        let bytes = [0xc6, 0xe0, 0x04];

        assert_eq!(
            primary_key(&armor(ArmorKind::PublicKey, &bytes), ArmorKind::PublicKey),
            Err(KeyCheckError::MalformedPacket("partial length in a key packet"))
        );
    }

    #[test]
    fn test_refuses_an_unknown_algorithm() {
        let public_part = [4, 0x66, 0x00, 0x00, 0x00, 99, 0x00];

        assert_eq!(
            primary_key(&armor(ArmorKind::PublicKey, &packet(6, &public_part)), ArmorKind::PublicKey),
            Err(KeyCheckError::UnsupportedAlgorithm(99))
        );
    }

    #[test]
    fn test_refuses_an_unknown_version() {
        let public_part = [3, 0x66, 0x00, 0x00, 0x00, 1];

        assert_eq!(
            primary_key(&armor(ArmorKind::PublicKey, &packet(6, &public_part)), ArmorKind::PublicKey),
            Err(KeyCheckError::UnsupportedVersion(3))
        );
    }

    fn account_public_key() -> String {
        armor(ArmorKind::PublicKey, &packet(6, &rsa_public_part(0xc1)))
    }

    #[test]
    fn test_accepts_the_account_key_with_a_new_passphrase() {
        let rotated = armor(ArmorKind::PrivateKey, &secret_key_packet(&rsa_public_part(0xc1), 254));

        assert_eq!(check_rotated_private_key(&rotated, &account_public_key()), Ok(()));
    }

    #[test]
    fn test_refuses_another_key() {
        let other = armor(ArmorKind::PrivateKey, &secret_key_packet(&rsa_public_part(0xd2), 254));

        assert_eq!(
            check_rotated_private_key(&other, &account_public_key()),
            Err(KeyCheckError::DifferentKey)
        );
    }

    #[test]
    fn test_refuses_the_account_key_without_a_passphrase() {
        let unprotected = armor(ArmorKind::PrivateKey, &secret_key_packet(&rsa_public_part(0xc1), 0));

        assert_eq!(
            check_rotated_private_key(&unprotected, &account_public_key()),
            Err(KeyCheckError::NotEncrypted)
        );
    }

    #[test]
    fn test_refuses_a_public_key_as_the_rotated_key() {
        assert_eq!(
            check_rotated_private_key(&account_public_key(), &account_public_key()),
            Err(KeyCheckError::NotArmored("PRIVATE KEY BLOCK"))
        );
    }

    #[test]
    fn test_refuses_a_rotation_when_the_account_key_is_unreadable() {
        let rotated = armor(ArmorKind::PrivateKey, &secret_key_packet(&rsa_public_part(0xc1), 254));

        assert_eq!(
            check_rotated_private_key(&rotated, ""),
            Err(KeyCheckError::NotArmored("PUBLIC KEY BLOCK"))
        );
    }

    #[test]
    fn test_refuses_an_oversized_block() {
        let armored = "A".repeat(MAX_ARMORED_LENGTH + 1);

        assert_eq!(
            primary_key(&armored, ArmorKind::PublicKey),
            Err(KeyCheckError::TooLarge)
        );
    }
}
