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
pub const MAX_ARMORED_LENGTH: usize = 256 * 1024;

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
