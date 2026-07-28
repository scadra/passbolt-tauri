---
title: Private key and passphrase lifecycle
sidebar_position: 7
---

# Private key and passphrase lifecycle

Follow the private key and the passphrase from the keyring to the Background webview and back: where each copy lives, for how long, and when it is wiped.

## What is secret

| Secret | Form | Stored at rest |
|---|---|---|
| Private key | Armored OpenPGP block, encrypted with the passphrase | OS keyring entry `account-secret`, field `user_private_armored_key` |
| Passphrase | Plain text typed by the user | Never |
| Session cookies, CSRF token | `name=value` pairs | Never: `CookieState` lives in memory only |
| Decrypted secrets | Plain text | Never by Rust; Background decrypts them on demand |

The private key never leaves the keyring unencrypted: Rust holds no OpenPGP library and never decrypts it. Only Background can unlock it, with the passphrase.

## Where each copy lives

| Holder | What | Type | Lifetime |
|---|---|---|---|
| `CredentialCache` (`src-tauri/src/state/credential_cache.rs`) | `AccountMetadata` and `AccountSecret` | `Mutex<Inner>` with both fields | From startup or import until the app exits. Kept across logouts: the auth screen needs them. |
| `AuthState` (`src-tauri/src/state/auth_state.rs`) | Passphrase | `Mutex<Option<Zeroizing<String>>>` | From sign-in until the workspace Background is ready, then taken once. |
| `MfaRequest` (`src-tauri/src/models/mfa_request.rs`) | Passphrase in the MFA event | `Option<Zeroizing<String>>` | The time of the handler call. |
| Background webview | Account kit (private key), passphrase | JavaScript memory, the browser extension's session storage | Until the Background page navigates away (mode change, logout, reload). |
| Rendered webview | Passphrase typed in the sign-in form or a passphrase prompt | JavaScript memory | Until the page navigates. |

## Zeroization

The project uses the `zeroize` crate (features `derive` and `serde`).

| Item | Mechanism |
|---|---|
| `AccountSecret` | `#[derive(Zeroize, ZeroizeOnDrop)]`: every clone is wiped when dropped. Setting the cache to `None` wipes it. |
| `CredentialCache::replace_private_key` | Calls `user_private_armored_key.zeroize()` before writing the rotated key. |
| `CredentialCache::clear` | Sets both fields to `None` under one lock, so the secret is dropped and wiped atomically. |
| `CredentialCache::with_secret` | Lends a reference inside the lock scope, without a clone. |
| `AuthState::take_passphrase` | Returns the `Zeroizing<String>` itself, not a copy (commit `8229a5a`, "hand out the cached passphrase zeroized"). |
| `key_validation::dearmor` | Decodes into `Zeroizing<Vec<u8>>` and builds the base64 body in a `Zeroizing<String>`. |
