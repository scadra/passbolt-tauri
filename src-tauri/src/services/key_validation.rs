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
