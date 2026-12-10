# Memory Security

Sensitive data that cannot be persisted (passphrase, private key) must still live in RAM during normal operation. Memory security is about ensuring that data is held in RAM only as long as strictly necessary, wiped immediately after use, and never cloned or leaked through normal code paths.

---

## Zeroize

The `zeroize` crate (RustCrypto) provides two mechanisms used in this project:

**`Zeroizing<T>`** — a wrapper that calls `zeroize()` on its contents when dropped. Used for short-lived sensitive values (the passphrase in transit).

**`ZeroizeOnDrop`** — a derive macro that implements `Drop` to zero all fields. Used for structs that must be scrubbed when they go out of scope (the account secret).

Without these, Rust's default drop frees memory but does not clear it. The freed bytes remain on the heap and are readable via forensic tools, heap dumps, or swap files until the OS reuses the page.

---

## The passphrase

Source: `src-tauri/src/state/auth_state.rs`

```rust
pub struct AuthState {
    passphrase: Mutex<Option<Zeroizing<String>>>,
}
```

The passphrase is stored as `Option<Zeroizing<String>>` inside a `Mutex`. The `Zeroizing` wrapper ensures that if the `Option` is replaced or the `Mutex` guard is dropped, the string bytes are zeroed before the memory is freed.

**Set** (`set_passphrase`): wraps the plain `String` in `Zeroizing::new()`.

**Take** (`take_passphrase`): one-shot consumption. The `Option` is set to `None`, dropping the `Zeroizing<String>` — which triggers the zero. The returned `String` is a clone of the content extracted before the zero. Subsequent calls return `None`.

```rust
pub fn take_passphrase(&self) -> Option<String> {
    self.passphrase.lock().unwrap().take().map(|z| z.as_str().to_owned())
}
```

The passphrase is only held during the 2-hop relay (auth → workspace webview transition). It is set when Background signals `AFTER_LOGIN` and consumed when Rust sends `STORE_PASSPHRASE` to the workspace Background. At no point during normal operation does the passphrase sit in `AuthState` for longer than a webview reload.

---

## The account secret

Source: `src-tauri/src/models/account_secret.rs`

```rust
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct AccountSecret {
    pub user_id: String,
    pub user_private_armored_key: String,
}
```

`ZeroizeOnDrop` generates a `Drop` implementation that calls `zeroize()` on every field. When an `AccountSecret` is dropped — including when an `Option<AccountSecret>` is set to `None` — both strings are zeroed.

The private key in `user_private_armored_key` is still passphrase-encrypted (OpenPGP armored format). Even if an attacker could read the zeroed-then-freed memory, they would get an encrypted key, not a usable one. The zeroize is a defense-in-depth measure against memory forensics, not the primary key protection.

**In `CredentialCache`**, setting `secret = None` (on logout or `clear()`) triggers the zero:

```rust
pub fn clear(&self) {
    let mut guard = self.inner.write();
    guard.metadata = None;
    guard.secret = None;  // ZeroizeOnDrop fires here
}
```

`clear()` is atomic under a single write lock — there is no window where one field is `None` while the other still holds its value.

---

## CredentialCache

Source: `src-tauri/src/state/credential_cache.rs`

The cache holds the in-memory copy of both keyring entries, avoiding repeated OS keyring reads during a session. It uses `RwLock` (not `Mutex`) because reads are frequent (every IPC handler that needs account data) while writes only happen at login/logout boundaries.

```rust
struct Inner {
    metadata: Option<AccountMetadata>,
    secret: Option<AccountSecret>,
}

pub struct CredentialCache {
    inner: RwLock<Inner>,
}
```

`with_secret()` provides scoped access to the secret without cloning it:

```rust
pub fn with_secret<R>(&self, callback: impl FnOnce(Option<&AccountSecret>) -> R) -> R {
    let guard = self.inner.read();
    callback(guard.secret.as_ref())
}
```

The callback runs under the read guard. The secret never leaves the lock as a clone. Callers that do call `get_secret()` (which clones) receive a `ZeroizeOnDrop` value — it is scrubbed when they drop it.

---

## What is NOT zeroized

`AccountMetadata` is not zeroized — it contains only public information (username, domain, security token, public keys). Zeroing it would provide no security benefit.

Session cookies (`CookieState`) are not zeroized. They are cleared on logout (`cookies.clear()`) but the clear is not a zeroize — it is a `HashMap::clear()` which frees but does not overwrite. Cookie values are session tokens, not key material, and are already short-lived by design.

---

## Debug builds

In debug builds, `debug_service::open_devtools()` opens the DevTools panel on both webviews. The DevTools Memory tab can inspect the JS heap. This is intentional for development — debug builds are not subject to the same confidentiality requirements as release builds. DevTools are compiled out in release via `cfg!(debug_assertions)`.

Additionally, in debug builds the credential service writes to files instead of the OS keyring (see [[07 - Credential Storage]]). File-based credentials have no OS-level access control and should never be used in production.
