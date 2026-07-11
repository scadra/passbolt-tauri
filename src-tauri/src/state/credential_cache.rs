use log::trace;
use zeroize::Zeroize;

use crate::models::account_metadata::AccountMetadata;
use crate::models::account_secret::AccountSecret;
use crate::utils::sync::RwLock;

/// Inner state protected by a single lock so that `clear()` is atomic
/// and metadata/secret cannot be observed in an inconsistent state.
struct Inner {
    metadata: Option<AccountMetadata>,
    secret: Option<AccountSecret>,
}

/// In-memory cache for keyring credentials.
///
/// Avoids redundant OS keyring reads (and macOS Keychain prompts) within
/// a session. `AccountSecret` implements `ZeroizeOnDrop`, so assigning
/// `None` scrubs the private key from memory.
///
/// Uses a single `RwLock` so `clear()` is atomic — no window where one
/// field is `None` while the other still holds a value. Read-heavy:
/// every IPC handler that needs metadata or secret reads, while writes
/// only happen at login/logout boundaries.
pub struct CredentialCache {
    inner: RwLock<Inner>,
}

impl Default for CredentialCache {
    fn default() -> Self {
        Self::new()
    }
}

impl CredentialCache {
    pub fn new() -> Self {
        Self {
            inner: RwLock::new(Inner {
                metadata: None,
                secret: None,
            }),
        }
    }

    pub fn set_metadata(&self, metadata: AccountMetadata) {
        self.inner.write().metadata = Some(metadata);
    }

    /// Get cached metadata.
    pub fn get_metadata(&self) -> Option<AccountMetadata> {
        let guard = self.inner.read();
        let result = guard.metadata.clone();
        if result.is_some() {
            trace!("[CredentialCache] metadata hit");
        } else {
            trace!("[CredentialCache] metadata miss");
        }
        result
    }

    pub fn set_secret(&self, secret: AccountSecret) {
        self.inner.write().secret = Some(secret);
    }

    /// Get cached secret. Caller should drop promptly (`ZeroizeOnDrop` scrubs on drop).
    pub fn get_secret(&self) -> Option<AccountSecret> {
        let guard = self.inner.read();
        let result = guard.secret.clone();
        if result.is_some() {
            trace!("[CredentialCache] secret hit");
        } else {
            trace!("[CredentialCache] secret miss");
        }
        result
    }

    /// Access the secret without cloning (reference scoped to lock).
    /// The callback runs under the read guard, so it must be synchronous —
    /// do not `.await` inside it (the guard is not Send across awaits).
    pub fn with_secret<R>(&self, callback: impl FnOnce(Option<&AccountSecret>) -> R) -> R {
        let guard = self.inner.read();
        callback(guard.secret.as_ref())
    }

    /// Replace the private key of the cached secret, after a rotation.
    ///
    /// The previous key is wiped before it is replaced. Returns false, and
    /// changes nothing, when no secret is cached: it is read from the keyring
    /// the next time it is needed.
    pub fn replace_private_key(&self, armored_key: &str) -> bool {
        let mut guard = self.inner.write();
        let Some(secret) = guard.secret.as_mut() else {
            return false;
        };
        secret.user_private_armored_key.zeroize();
        secret.user_private_armored_key = armored_key.to_string();
        trace!("[CredentialCache] private key replaced");
        true
    }

    /// Clear both metadata and secret (`ZeroizeOnDrop` scrubs the key).
    pub fn clear(&self) {
        let mut guard = self.inner.write();
        guard.metadata = None;
        guard.secret = None;
        trace!("[CredentialCache] cleared");
    }
}
