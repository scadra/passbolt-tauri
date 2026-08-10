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
