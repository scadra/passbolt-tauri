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
