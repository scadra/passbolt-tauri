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
| `CredentialCache` (`src-tauri/src/state/credential_cache.rs`) | `AccountMetadata` and `AccountSecret` | `RwLock<Inner>` with both fields | From startup or import until the app exits. Kept across logouts: the auth screen needs them. |
| `AuthState` (`src-tauri/src/state/auth_state.rs`) | Passphrase | `Mutex<Option<Zeroizing<String>>>` | From sign-in until the workspace Background is ready, then taken once. |
| `MfaRequest` (`src-tauri/src/models/mfa_request.rs`) | Passphrase in the MFA event | `Option<Zeroizing<String>>` | The time of the handler call. |
| Background webview | Account kit (private key), passphrase | JavaScript memory, the browser extension's session storage | Until the Background page navigates away (mode change, logout, reload). |
| Rendered webview | Passphrase typed in the sign-in form or a passphrase prompt; secrets the user reveals | JavaScript memory | Until the page navigates. |
| Tray popup | Passphrase typed when signing in from the popup; secrets the user reveals or copies | JavaScript memory of `ExtQuickAccess` | Until the popup is reloaded: only `redirect_to_workspace` does it, not **Lock** nor logout. |

## Zeroization

The project uses the `zeroize` crate (features `derive` and `serde`).

| Item | Mechanism |
|---|---|
| `AccountSecret` | `#[derive(Zeroize, ZeroizeOnDrop)]`: every clone is wiped when dropped. Setting the cache to `None` wipes it. |
| `CredentialCache::replace_private_key` | Calls `user_private_armored_key.zeroize()` before writing the rotated key. |
| `CredentialCache::clear` | Sets both fields to `None` under one lock, so the secret is dropped and wiped atomically. |
| `CredentialCache::with_secret` | Lends a reference inside the lock scope, without a clone. |
| `AuthState::set_passphrase` | Wraps the passphrase in `Zeroizing` at once; a second call drops, and wipes, the previous one. |
| `AuthState::take_passphrase` | Returns the `Zeroizing<String>` itself, not a copy (commit `8229a5a`, "hand out the cached passphrase zeroized"). |
| `key_validation::dearmor` | Decodes into `Zeroizing<Vec<u8>>` and builds the base64 body in a `Zeroizing<String>`. |

## The passphrase relay

The sign-in page and the workspace run in two different Background pages: the auth bundle checks the passphrase, then the Background webview navigates to the workspace bundle, which loses the JavaScript memory of the first one. Rust carries the passphrase across that navigation, in two hops.

```mermaid
sequenceDiagram
  participant RV as Rendered auth
  participant BGA as Background auth
  participant R as Rust
  participant BGW as Background workspace
  RV->>BGA: passbolt.auth.login, passphrase
  BGA->>BGA: checkPassphrase, GPGAuth login
  BGA->>R: passbolt.auth.after-login, passphrase
  R->>R: AuthState.set_passphrase, Zeroizing
  R->>BGW: navigate Background to index-workspace.html
  BGW->>R: passbolt.background.is-ready
  R->>R: take_passphrase, one-shot
  R->>BGW: passbolt.background.store-passphrase
  BGW->>BGW: PassphraseStorageService.set passphrase, -1
  R->>RV: navigate Rendered to index-workspace.html
```

1. `DesktopAuthenticateController` checks the passphrase against the private key, signs in, and asks the server whether MFA is required.
2. Without MFA it emits `passbolt.auth.after-login` with the passphrase. With MFA it emits `passbolt.auth.redirect-to-mfa` with `{provider, passphrase}`.
3. `auth_service::after_login` or `require_mfa` caches the passphrase in `AuthState` and calls `mark_signed_in`.
4. `redirect_to_workspace` navigates the Background webview. After MFA, this happens once the Rendered webview reaches the server's root URL.
5. When the workspace Background sends `passbolt.background.is-ready`, `deliver_cached_passphrase` takes the passphrase and sends it with `passbolt.background.store-passphrase` and a fresh `requestId`.
6. `DesktopPassphraseStorageController` stores it with `PassphraseStorageService.set(passphrase, -1)`: kept for the session, with no timeout.

`passbolt.auth.after-login`, `passbolt.auth.redirect-to-mfa` and `passbolt.background.store-passphrase` are reserved: Rendered and the tray popup cannot send them on their own channels.

A sign-in started in the tray popup follows the same relay: the popup sends `passbolt.auth.login` to Background, and `redirect_to_workspace` then reloads the popup so that it opens on its home screen. With MFA, `require_mfa` hides the popup and the main window shows the MFA page.

The passphrase lives in `chrome.storage.session` in Background. Only `chrome.storage.local` is mirrored to Rendered by `storagePolyfill.js`, so the remembered passphrase is not copied to the visible webview.

## The private key flow

```mermaid
sequenceDiagram
  participant KR as OS keyring
  participant R as Rust
  participant BG as Background
  R->>KR: get_account_metadata, get_account_secret
  KR-->>R: account-metadata, account-secret
  R->>R: CredentialCache.set_metadata, set_secret
  BG->>R: passbolt.background.listener-ready
  R->>BG: passbolt.account.set-current, accountMetaData + accountSecret
```

- At startup, `main.rs::determine_initial_mode` reads both entries once and caches them, to avoid a second keychain prompt on macOS.
- Each time a Background page signals `passbolt.background.listener-ready`, `auth_service::send_account_kit` sends the kit with a request ID it registers itself, so Background's answer is accepted.
- On import, `account_service::save_account` writes both entries and caches them.
- On key rotation, Background sends `passbolt.background.rotate-private-key`. Rust checks the key (see [Key verification](key-verification.md)), writes it to the keyring, then `CredentialCache::replace_private_key` wipes the old cached key in place and stores the new one, so a new sign-in in the same run uses the new passphrase.

## Logout and session expiry

| Event | What Rust clears |
|---|---|
| `passbolt.auth.logout`, the tray **Lock** item, or a navigation to `.../auth/login` | `auth_service::logout`: both main webviews go to auth mode and `navigate_both_webviews` clears `CookieState`. The Background pages that held the passphrase and the decrypted data are unloaded. The tray popup is not reloaded. |
| Closing the main window | Nothing: the window is hidden, the workspace stays unlocked. |
| `passbolt.auth.after-logout` (session expired) | Sets the mode to `Auth`. The user's **Sign in** click sends `passbolt.tab.reload`, which reloads both webviews. |
| Failed sign-in after a fresh import | `account_service::rollback_import` removes both keyring entries. Only when `import_pending` is true, so an established account survives a mistyped passphrase. |

The credential cache is not cleared on logout: the account metadata and the encrypted private key stay in Rust memory until the app exits.

:::caution
Zeroization covers the Rust types above, not every copy. The passphrase and the account kit also travel as `serde_json::Value` inside `IpcMessage`, and `deliver_cached_passphrase` copies the passphrase into a `serde_json::Value::String` to send it. Those copies are ordinary heap strings. JavaScript memory is not wiped either. See [Known limitations](known-limitations.md).
:::

## Related

- [OS credential storage](credential-storage.md)
- [Key verification](key-verification.md)
- [Logging and secrets hygiene](logging.md)
- [Services](../services/README.md)
