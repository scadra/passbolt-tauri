---
title: OS credential storage
sidebar_position: 8
---

# OS credential storage

Find out where the account is stored on each operating system, what each entry holds, and which code may write to it.

## Two entries per account

`KeyringService` (`src-tauri/src/services/keyring_service.rs`) uses the service name `com.passbolt.desktop` and two keys:

| Key | Type | Content | Secret |
|---|---|---|---|
| `account-metadata` | `AccountMetadata`, JSON | `domain`, `user_id`, `username`, `first_name`, `last_name`, `security_token` (`code`, `color`, `textcolor`), `server_public_armored_key`, `user_public_armored_key`, `theme`, `locale` | No, but it pins the trusted domain and the server key |
| `account-secret` | `AccountSecret`, JSON | `user_id`, `user_private_armored_key` | The private key, still encrypted with the passphrase |

The `domain` field is what Rust uses as the trusted domain: `NavigationState::set_trusted_domain(metadata.domain)` at startup and after import. Every HTTP origin check, navigation check and CSP `img-src` depends on it.
