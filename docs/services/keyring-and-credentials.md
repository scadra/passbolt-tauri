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
