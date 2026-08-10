# Credential Storage

Account credentials are persisted across sessions in the OS-native secure credential store. No credentials are written to files or to the app's data directory in production.

Source: `src-tauri/src/services/keyring_service.rs`

---

## Two entries

The keyring stores exactly two entries per account, under service name `com.passbolt.desktop`:

| Key | Content | Sensitivity |
|---|---|---|
| `account-metadata` | Domain, user ID, username, first/last name, security token, server public key, user public key, theme, locale | Public — no private key material |
| `account-secret` | User private PGP key (armored, passphrase-encrypted) | Private — the key is encrypted but must be protected |

**Why two entries?**

Metadata is read on every app boot to display the login screen (username, security token, server name). Reading it should not require the same level of access as the private key. Separating them allows the metadata to be read without unlocking the secret entry, and allows the secret to be deleted independently (e.g., during key rotation).

---

## What is stored

### AccountMetadata

```rust
pub struct AccountMetadata {
    pub domain: String,
    pub user_id: String,
    pub username: String,
    pub first_name: String,
    pub last_name: String,
    pub security_token: SecurityToken,        // code, color, text_color
    pub server_public_armored_key: String,
    pub user_public_armored_key: String,
    pub theme: Option<String>,
    pub locale: Option<String>,
}
```

The security token (code + colors) is the anti-phishing visual shown on the login screen. It is stored in metadata so it can be displayed before the user enters their passphrase.

### AccountSecret

```rust
#[derive(ZeroizeOnDrop)]
pub struct AccountSecret {
    pub user_id: String,
    pub user_private_armored_key: String,  // OpenPGP armored, passphrase-encrypted
}
```

The private key is stored in its encrypted form. The keyring protects it at the OS level; the passphrase encrypts it at the cryptographic level. An attacker who extracts the keyring entry still cannot use the key without the passphrase.

`ZeroizeOnDrop` ensures the key is wiped from RAM when the struct is dropped. See [[06 - Memory Security]].

---

## OS backends

### macOS — Keychain

Uses the `keyring` crate (`keyring::Entry::new(service, key)`). Stores credentials in the macOS Keychain. Access is controlled by the OS — the app must be code-signed and the user may be prompted on first access.

```rust
let entry = keyring::Entry::new(&self.service_name, key)?;
entry.set_password(value)?;
```

### Windows — PasswordVault (WinRT)

**Not** `Win32 CredWrite`. The Win32 credential API caps password fields at 2560 bytes — insufficient for an armored PGP private key. The app uses the WinRT `PasswordVault` API instead, which has no size limit and is compatible with MSIX deployment.

```rust
let vault = PasswordVault::new()?;
let credential = PasswordCredential::CreatePasswordCredential(&resource, &username, &value)?;
vault.Add(&credential)?;
```

`PasswordVault` does not support overwriting — an existing credential must be deleted before writing a new one. The `write()` implementation calls `delete()` first.

### Linux — Secret Service

Uses the `keyring` crate with the `sync-secret-service` feature, which targets the [Secret Service API](https://specifications.freedesktop.org/secret-service/latest/) (GNOME Keyring, KWallet). The `crypto-rust` feature enables a pure-Rust crypto backend, removing the dependency on OpenSSL for the keyring encryption.

---

## In-memory cache

After reading from the keyring, credentials are cached in `CredentialCache` for the session. This avoids repeated keyring reads (and potential macOS Keychain prompts) during workspace operation.

```
Boot → read keyring → populate CredentialCache → serve from cache during session
Logout → CredentialCache::clear() → ZeroizeOnDrop wipes AccountSecret from RAM
```

The cache is never persisted. It lives only in the process's memory.

---

## Lifecycle

| Event | Keyring operation |
|---|---|
| First launch (import) | `create_account(metadata, secret)` — writes both entries |
| App boot | `get_account_metadata()` — read metadata to show login screen |
| Login | `get_account_secret()` — read secret to send to Background |
| Theme/locale change | `update_theme()` / `update_locale()` — partial metadata update |
| Key rotation | `update_private_key()` — replaces only the armored key in `account-secret` |
| Account deletion | `remove_account()` — deletes both entries |

---

## Debug builds

In debug builds, `KeyringService` writes to files in `~/.local/share/com.passbolt.desktop/debug-credentials/` instead of the OS keyring. This avoids macOS Keychain prompts and permission issues during development.

Files written:
- `account-metadata.json`
- `account-secret.json`

**These files have no OS-level access control.** Any process running as the same user can read them. Debug builds must never be used to store real credentials.
