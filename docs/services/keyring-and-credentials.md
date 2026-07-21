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
