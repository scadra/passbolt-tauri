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
