use base64::Engine as _;
use passbolt::services::key_validation::{
    check_rotated_private_key, primary_key, ArmorKind, KeyCheckError, MAX_ARMORED_LENGTH,
};

/// The armor label of a block of this kind.
fn label(kind: ArmorKind) -> &'static str {
    match kind {
        ArmorKind::PublicKey => "PUBLIC KEY BLOCK",
        ArmorKind::PrivateKey => "PRIVATE KEY BLOCK",
    }
}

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
        label = label(kind),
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
