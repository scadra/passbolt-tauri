---
title: Keyring and credentials
sidebar_position: 4
---

# Keyring and credentials

This page documents how the account is stored in the OS keyring (`keyring_service`), cached in memory (`CredentialCache`) and updated (`settings_service`).

## What is stored

`src-tauri/src/services/keyring_service.rs` keeps two entries under the service name `com.passbolt.desktop`.

| Entry key | Content | Model |
|---|---|---|
| `account-metadata` | JSON: domain, user, names, security token, server and user public keys, theme, locale | `AccountMetadata` |
| `account-secret` | JSON: user ID and armored private key, still encrypted by the passphrase | `AccountSecret` |

The private key is never decrypted in Rust. Only the Background webview unlocks it with the passphrase.

## Storage backends

`read`, `write` and `delete` are private and compiled per platform.

| Platform | Backend | Notes |
|---|---|---|
| macOS, Linux | `keyring` crate v3 (`apple-native`, `sync-secret-service`, `crypto-rust`) | `keyring::Entry::new(service_name, key)`. Deleting a missing entry (`keyring::Error::NoEntry`) is a success. |
| Windows | WinRT `Windows.Security.Credentials.PasswordVault` | Resource = entry key, user name = service name. No 2560-byte limit, unlike Win32 `CredWrite`, which matters for armored PGP keys. `write` deletes first, because `PasswordVault` does not overwrite. |

:::note
There is no debug-only file backend in the current code: debug builds use the OS keyring too.
:::

## KeyringService

```rust
pub struct KeyringService {
    service_name: String,
}
```

`KeyringService::default()` uses `com.passbolt.desktop`. `KeyringService::new(service_name)` sets another name; the tests use `com.passbolt.test.NAME` so that they do not touch a real account.

| Method | Returns | Description |
|---|---|---|
| `has_account(&self)` | `bool` | True when `get_account_metadata` returns a value. |
| `get_account_metadata(&self)` | `Option<AccountMetadata>` | Reads and parses `account-metadata`. A parse error is logged and gives `None`. |
| `save_account_metadata(&self, metadata)` | `Result<(), AppError>` | Serialises and writes `account-metadata`. |
| `get_account_secret(&self)` | `Option<AccountSecret>` | Reads and parses `account-secret`. |
| `save_account_secret(&self, secret)` | `Result<(), AppError>` | Writes `account-secret`. |
| `create_account(&self, metadata, secret)` | `Result<(), AppError>` | Writes metadata then secret. Used by the import. |
| `remove_account(&self)` | `Result<(), AppError>` | Deletes both entries. Used by the import rollback. |
| `update_theme(&self, theme)` | `Result<(), AppError>` | Read-modify-write of `metadata.theme`. |
| `update_locale(&self, locale)` | `Result<(), AppError>` | Read-modify-write of `metadata.locale`. |
| `update_security_token(&self, token)` | `Result<(), AppError>` | Replaces `metadata.security_token`. |
| `update_private_key(&self, armored_key)` | `Result<(), AppError>` | Replaces `secret.user_private_armored_key`. |

Every `update_*` method fails with `AppError::CredentialError("No account to update")` when no entry exists. Backend failures are `AppError::CredentialError` with a message such as `Keyring write error: ...` or `PasswordVault write error: ...`; JSON failures are `AppError::SerializationError`.

### Who calls it

| Caller | Methods |
|---|---|
| `main.rs` `determine_initial_mode` | `get_account_metadata`, `get_account_secret` |
| `auth_service::send_account_kit` | `get_account_metadata`, `get_account_secret` (cache misses only) |
| `account_service::save_account` | `create_account` |
| `account_service::rollback_import` | `remove_account` |
| `settings_service` | `update_theme`, `update_locale`, `update_security_token`, `get_account_metadata`, `update_private_key` |

## CredentialCache

`src-tauri/src/state/credential_cache.rs` keeps the account in memory, as `state.credentials`, so the keyring (and the macOS Keychain prompt) is read once per run.

A single `RwLock<Inner>` (the poison-free wrapper of `utils/sync.rs`) holds `metadata: Option<AccountMetadata>` and `secret: Option<AccountSecret>`, so `clear()` is atomic and readers do not block each other. `get_metadata` and `get_secret` log a `trace!` hit or miss line, never the value.

| Method | Description |
|---|---|
| `set_metadata(metadata)` / `get_metadata()` | Store or clone the metadata. |
| `set_secret(secret)` / `get_secret()` | Store or clone the secret. Each clone is a new allocation of the key, wiped on drop by `ZeroizeOnDrop`. |
| `with_secret(callback)` | Lend `Option<&AccountSecret>` to a callback without cloning. The callback runs under the read guard: it must not `await`. |
| `replace_private_key(armored_key) -> bool` | Zeroize the old key in place, then store the new one. Returns false and changes nothing when no secret is cached. |
| `clear()` | Drop both values; the secret is wiped on drop. |

The tests cover `clear` and `with_secret`, but no service calls them today. A logout keeps the cache, because the auth screen needs the identity.

## settings_service

`src-tauri/src/services/settings_service.rs` writes user preferences coming from Background.

### apply_vault_write

```rust
pub fn apply_vault_write(topic: &str, ipc: &IpcMessage)
```

| Topic | Payload in `message` | Keyring call |
|---|---|---|
| `passbolt.background.set-theme` | a string, for example `"midgar"` | `update_theme` |
| `passbolt.background.set-locale` | a string, for example `"fr-FR"` | `update_locale` |
| `passbolt.background.set-security-token` | `{"code": "ABC", "color": "#ff0000", "textcolor": "#ffffff"}` | `update_security_token` |

A payload of the wrong type is ignored. A keyring failure is logged as a warning. After the write, `handle_vault_write` forwards the same message to Rendered with `buffer_or_forward_to_rendered`, so the UI can apply it.

### rotate_private_key

Replace the stored private key after the user changed the passphrase.

```rust
pub fn rotate_private_key(armored_key: &str) -> bool
```

- Triggered by `passbolt.background.rotate-private-key`, whose `message` is the armored key as a string.
- Reads the metadata from the keyring; without an account it returns false.
- Calls `key_validation::check_rotated_private_key(armored_key, &metadata.user_public_armored_key)`. The new block must hold the same primary key as the account public key, and that key must be passphrase-protected.
- Calls `update_private_key`, then returns true.

When it returns true, `handle_rotate_key` also calls `state.credentials.replace_private_key`, so a new sign-in in the same run uses the key with its new passphrase.

```mermaid
flowchart TD
    A["rotate-private-key from Background"] --> B{"account metadata in keyring?"}
    B -- no --> X["return false"]
    B -- yes --> C{"check_rotated_private_key"}
    C -- "DifferentKey / NotEncrypted / parse error" --> X
    C -- ok --> D["keyring.update_private_key"]
    D -- error --> X
    D -- ok --> E["credentials.replace_private_key"]
```

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/services/keyring_service.rs` | 11 tests on a real OS keyring with per-test service names: `has_account_returns_false_when_empty`, `create_account_then_has_account_returns_true`, `get_metadata_returns_saved_data`, `get_secret_returns_saved_data`, `remove_account_clears_all`, `update_theme_persists`, `update_locale_persists`, `update_security_token_persists`, `update_private_key_persists`, `create_account_overwrites_existing`, `update_theme_without_account_returns_error`. |
| `src-tauri/tests/state/credential_cache.rs` | 18 tests: get before set, set and get, atomic `clear` (also on an empty cache), overwrite, `with_secret` with and without a secret, `default` and `new` alike, `replace_private_key` with and without a cached secret. |
| `src-tauri/tests/services/key_validation.rs` | The rotation checks, see [Validation helpers](validation.md). |

:::caution
The keyring tests need a working keyring: Keychain on macOS, a Secret Service daemon on Linux. On a headless runner without one they fail; the `test:rust` job of `.gitlab-ci.yml` starts `dbus-launch` and an unlocked `gnome-keyring-daemon` for them, the GitHub `sonarqube.yml` workflow does not.
:::

## Related

- [Validation helpers](validation.md): the key packet checks behind `rotate_private_key`.
- [Models](models.md): `AccountMetadata`, `SecurityToken`, `AccountSecret`.
- [Authentication and account](auth-and-account.md): import, rollback, account kit.
- [Security](../security/README.md): why the key is checked before it is stored.
