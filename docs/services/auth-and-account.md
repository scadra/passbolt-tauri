---
title: Authentication and account
sidebar_position: 2
---

# Authentication and account

This page documents `auth_service` and `account_service`, the two services that move the app between the import, auth and workspace modes.

`src-tauri/src/services/auth_service.rs` orchestrates the sign-in lifecycle: it caches the passphrase, hands the account to Background, and navigates the webviews. `src-tauri/src/services/account_service.rs` persists an imported account and rolls it back when its first sign-in fails.

## Boot: choose the first mode

Before any service runs, `determine_initial_mode` in `src-tauri/src/main.rs` reads the keyring once.

| Keyring content | Effect | Mode |
|---|---|---|
| `account-metadata` found | `credentials.set_metadata`, `navigation.set_trusted_domain(metadata.domain)`, then `credentials.set_secret` if `account-secret` is found too | `AppMode::Auth` |
| nothing | none | `AppMode::Import` |

The secret is cached at boot on purpose: it avoids a second Keychain prompt when `send_account_kit` runs.
