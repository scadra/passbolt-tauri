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

## Backends per OS

| OS | Backend | Code |
|---|---|---|
| macOS | Keychain, through the `keyring` crate with `apple-native` | `keyring::Entry::new(service, key)` |
| Linux | Secret Service (GNOME Keyring, KWallet), through `keyring` with `sync-secret-service` and `crypto-rust` | Same |
| Windows | `Windows.Security.Credentials.PasswordVault` (WinRT), through the `windows` crate with `Security_Credentials` | `PasswordVault::Retrieve`, `PasswordCredential::CreatePasswordCredential`, `PasswordVault::Add`, `Remove` |

On Windows the code does not use the `keyring` crate: Win32 `CredWrite` caps a password at 2560 bytes, too small for an armored private key, while `PasswordVault` has no such limit and works under MSIX. On Windows the resource is the key name and the user name is `com.passbolt.desktop`. A write first deletes the existing credential, because `PasswordVault` does not overwrite.

The `keyring` dependency also enables `windows-native`, but the Windows code path does not call it.

:::note
`CLAUDE.md` mentions a debug-build fallback to files under `~/.local/share/com.passbolt.desktop/debug-credentials/`. The current `KeyringService` has no such fallback: debug and release builds both use the OS keyring.
:::

## Who writes to the keyring

Every write comes from a native topic handled in Rust. All of them are reserved: Rendered and the tray popup cannot send them on their own channels (but see [Known limitations](known-limitations.md) for a webview that emits on the Background channel).

| Trigger | Function | Writes |
|---|---|---|
| `passbolt.background.save-account` (import) | `account_service::save_account` → `create_account` | Both entries |
| `passbolt.background.authentication-error` with an import pending | `account_service::rollback_import` → `remove_account` | Deletes both entries |
| `passbolt.background.set-theme` | `settings_service::apply_vault_write` → `update_theme` | `account-metadata.theme` |
| `passbolt.background.set-locale` | `update_locale` | `account-metadata.locale` |
| `passbolt.background.set-security-token` | `update_security_token` | `account-metadata.security_token` |
| `passbolt.background.rotate-private-key` | `settings_service::rotate_private_key` → `update_private_key` | `account-secret.user_private_armored_key`, after `key_validation::check_rotated_private_key`; then the cached copy is replaced |

No topic writes `domain`, the user's public key or `server_public_armored_key` after the import.

### Import and rollback

`save_account` accepts the nested `{accountMetaData, accountSecret}` shape, its snake-case variant, or a flat DTO. After the write it sets `import_pending` to true. The first successful sign-in (`after-login` or `redirect-to-mfa`) calls `auth_service::mark_signed_in`, which sets it back to false.

`rollback_import` only removes the account when `can_rollback_import` returns true. Background reports every sign-in failure, a mistyped passphrase included; this rule (commit `db3fc04`) keeps such a failure from deleting an established account.

## Reading and caching

- `determine_initial_mode` reads both entries at startup and fills `CredentialCache`. With an account, the app starts in auth mode; without one, in import mode.
- `auth_service::send_account_kit` uses the cache and falls back to the keyring.
- Parse failures are logged with `warn!` and treated as "no account".
- The **Lock** item of the tray menu and a logout keep the cache: the auth screen needs the metadata and the encrypted key.

## Related

- [Private key and passphrase lifecycle](secrets-lifecycle.md)
- [Key verification](key-verification.md)
- [Services](../services/README.md)
