use base64::Engine as _;
use passbolt::services::key_validation::{primary_key, ArmorKind, KeyCheckError, MAX_ARMORED_LENGTH};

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
