---
title: Account lifecycle
sidebar_position: 10
---

# Account lifecycle

This page follows an account from its first import to sign-in, MFA, the workspace, logout and session expiry, naming every message and Rust function on the way.

## The big picture

```mermaid
flowchart LR
  A["First launch, no account"] -->|import account kit| B["Account saved in keyring"]
  B --> C["Auth: sign in"]
  C -->|wrong passphrase on a new import| A
  C -->|MFA required| D["Server MFA page in Rendered"]
  C -->|signed in| E["Workspace"]
  D -->|verified| E
  E -->|logout or Lock| C
  E -->|session expired| C
  F["Next launch, account found"] --> C
```

## 1. Import the account

On first launch, `determine_initial_mode()` finds no `account-metadata` in the keyring and boots in import mode. `MainImport` clears `localStorage` and listens to the import events. Rendered shows `AppImport`.

1. Rendered sends the account kit and the passphrase to Background for checks: `passbolt.background.verify-account-kit`, then `passbolt.auth-import.verify-passphrase`. Rust forwards them like any whitelisted request.
2. Rendered sends `passbolt.auth-import.import-account` with request ID `R`. Rust registers `R` and forwards it.
3. Background's `ImportAccountController` reads the verified kit from `AuthImportStorageService` and sends `passbolt.background.save-account` with the kit and `requestId: R` in the payload.
4. `BackgroundTopicService` calls `handle_save_account`, which calls `account_service::save_account()`.

`save_account()`:

1. Unwraps the payload and parses `AccountMetadata` and `AccountSecret`, either from `accountMetaData` and `accountSecret` (or their snake_case names), or from the flat object.
2. Writes both keyring entries with `KeyringService::create_account()`.
3. Caches them in `CredentialCache`, sets the trusted domain to `metadata.domain`, clears the cookie jar, sets the mode to `Auth` and `import_pending` to `true`.
4. Registers `R` in `pending_requests` under `passbolt.background.save-account`.
5. Navigates Rendered and Background to `index-auth.html`. The tray popup is not navigated.

A parse or keyring error sends an `ERROR` message on the request ID of the `save-account` message to Rendered, and the application stays in import mode.

## 2. Boot the auth mode

```mermaid
sequenceDiagram
  autonumber
  participant RV as Rendered
  participant R as Rust
  participant BG as Background
  BG->>R: passbolt.background.listener-ready
  R->>BG: passbolt.account.set-current with kit and new requestId
  BG->>BG: DesktopSetAccountController stores account, Config, theme, locale
  BG->>R: passbolt.background.is-ready
  R->>RV: SUCCESS on R, resolves the import request if one is pending
  BG->>R: SUCCESS on the set-current requestId
  BG->>BG: listen to AuthEvents, DesktopEvents, ...
  RV->>R: passbolt.rendered.is-ready
  R->>RV: passbolt.background.is-ready
  R->>BG: passbolt.rendered.is-ready
  BG->>BG: refresh the CSRF token
```

`send_account_kit()` reads metadata and secret from `CredentialCache`, or from the keyring if the cache is empty, and sends `{ accountMetaData, accountSecret }` on `passbolt.account.set-current` with a fresh request ID that it registers in `request_ids`. `MainAuth` clears `localStorage`, except the `resourceGridUserSetting-*` keys, before storing the account.

On a later launch, the same sequence runs, starting from `determine_initial_mode()` which finds the account and caches it.

## 3. Sign in

Rendered, or the login screen of the tray popup, sends `passbolt.auth.login` with the passphrase. Background's `DesktopAuthenticateController`:

1. Checks the passphrase against the private key (`LoginUserService.checkPassphrase`).
2. Fetches the organisation settings, which also loads the CSRF token.
3. Logs in to the server (`LoginUserService.login`).
4. Asks whether MFA is required.

| Outcome | Background sends | Rust |
|---|---|---|
| Signed in, no MFA | `passbolt.auth.after-login` with the passphrase | `auth_service::after_login()` |
| MFA required | `passbolt.auth.redirect-to-mfa` with `{ provider, passphrase }` | `auth_service::require_mfa()` |
| Any error | `ERROR` on the request ID, then `passbolt.background.authentication-error` | `account_service::rollback_import()` |

The HTTP requests of the login go through `passbolt.http.fetch`. Rust stores the session cookies the server sets in `CookieState` and sends them back on each request to the trusted domain.

### Failed sign-in

`rollback_import()` does something only when `import_pending` is true, that is, for an account imported in this run that never signed in. It then removes both keyring entries, clears the trusted domain, resets navigation, sets the mode to `Import` and navigates Rendered and Background to `index-import.html`. For an established account, a wrong passphrase only logs `Sign-in failed with no import pending — keeping the account`.

## 4. Enter the workspace

```mermaid
sequenceDiagram
  autonumber
  participant RV as Rendered
  participant R as Rust
  participant BG as Background
  BG->>R: passbolt.auth.after-login with passphrase
  R->>R: import_pending = false, AuthState.set_passphrase
  R->>R: reset_for_navigation, mode = Workspace
  R->>BG: navigate to index-workspace.html
  Note over RV: still shows the auth screen
  R->>R: navigate the tray popup to index-tray.html
  BG->>R: passbolt.background.listener-ready
  R->>BG: passbolt.account.set-current, no listener in workspace mode
  BG->>BG: LocalStorage.init and Config.init from sessionStorage, listen to events
  BG->>R: passbolt.background.is-ready
  R->>R: take_passphrase
  R->>BG: passbolt.background.store-passphrase
  R->>RV: navigate to index-workspace.html
  RV->>R: passbolt.rendered.is-ready
  R->>RV: buffered messages, then passbolt.background.is-ready
  R->>BG: passbolt.rendered.is-ready
```

- `MainWorkspace` does not read the account kit. It finds the account in the `_passbolt_data` that the storage polyfill of the auth Background copied to `sessionStorage`, which survives the navigation because the origin stays the same. The kit Rust still sends after `listener-ready` has no listener; its request ID expires after 30 minutes.
- Rendered finds `_passbolt_data` the same way: its `IPCHandler` copied it to its own `sessionStorage` in auth mode, and `WebviewStorage` falls back to it. See [Storage sync](../webviews/storage-sync.md).
- The tray popup is reloaded at the same time as Background, mounts again when Background is ready, and shows its home page.
- `DesktopPassphraseStorageController` stores the passphrase with `PassphraseStorageService.set(passphrase, -1)`, so the workspace can decrypt without asking for it again.
- Once ready, Background starts `StartLoopAuthSessionCheckService`, `KeepSessionAliveService` and its alarms.

## 5. Sign in with MFA

`auth_service::require_mfa()`:

1. Sets `import_pending` to `false`: the key and passphrase were accepted.
2. Hides the tray popup, in case the sign-in started there: the MFA page shows in the main window.
3. Caches the passphrase in `AuthState`.
4. Copies the cookies of `CookieState` into the Rendered webview with `cookie_service::inject_cookies_into_webview()`, so the server knows the session.
5. Sets `mfa_active` to `true`, which lets the Rendered guard accept MFA URLs on the trusted domain.
6. Navigates Rendered to `DOMAIN/mfa/verify/PROVIDER?redirect=/`.

The user completes the server's MFA page inside the Rendered webview. The server then redirects to the domain root. The Rendered guard sees `has_mfa_completed()`, blocks that navigation and calls `auth_service::handle_mfa_completed()` (the `on_page_load` check reaches it through `handle_mfa_completed_from_page_load()`), which:

1. Sets `mfa_active` to `false`.
2. Calls `redirect_to_workspace()`: Background and the tray popup are reloaded, Rendered stays on the MFA page.
3. Copies the cookies of the Rendered webview, including the MFA cookie, into `CookieState` in a spawned task (`cookies_for_url` deadlocks on the Windows main thread).

The rest is step 4: Background becomes ready, gets the passphrase, and Rust navigates Rendered to the workspace.

## 6. Use the workspace

While the workspace runs, Background sends these account updates to Rust:

| Topic | Rust | Effect |
|---|---|---|
| `passbolt.background.set-theme` | `settings_service::apply_vault_write` | Updates `theme` in `account-metadata`, then forwards to Rendered. |
| `passbolt.background.set-locale` | same | Updates `locale`. |
| `passbolt.background.set-security-token` | same | Updates `security_token`. |
| `passbolt.background.rotate-private-key` | `settings_service::rotate_private_key` | Checks the new key with `key_validation::check_rotated_private_key` against the account's public key, writes it to `account-secret`, then `CredentialCache::replace_private_key`. |

## 7. Log out or lock

1. Rendered or the tray popup sends `passbolt.auth.logout` with a request ID. Rust forwards it.
2. Background's `AuthLogoutController` calls the server's logout and sends `passbolt.auth.logout` without a request ID. In auth and workspace mode the topic is bound twice, by `desktopEvents.js` and by `authEvents.js`, so two controllers run.
3. `BackgroundTopicService` matches `AuthenticationTopics::LOG_OUT` and calls `auth_service::logout()`, which calls `navigate_both_webviews(Auth)`: it clears `CookieState` and navigates Rendered and Background to auth mode.

**Lock**, in the tray menu, calls the same `auth_service::logout()` directly. It skips steps 1 and 2: the server's logout is not called, the session cookies are only dropped from the jar.

In both cases the credential cache and the keyring stay, so the auth screen shows the same account. The passphrase stored by `PassphraseStorageService` was in the workspace Background's page and is gone with it. The tray popup is not reloaded: it keeps its page until the next sign-in.

There is no separate lock state: **Lock** is a logout without the server call.

## 8. Session expiry

Two paths bring the user back to the auth screen:

| Detected by | Path |
|---|---|
| Background's session check loop | `authSessionCheckService` sends `passbolt.auth.after-logout`. `auth_service::after_logout()` sets the mode to `Auth` without navigating, and the message is forwarded to Rendered, which shows a dialog. Its **Sign in** button sends `passbolt.tab.reload`, and `navigate_to_current_mode()` loads Rendered and Background in auth mode. |
| The Rendered guard | The server redirects Rendered to `.../auth/login`. The guard refuses the URL and calls `auth_service::logout()`. |

## 9. Quit

Closing the main window only hides it; **Quit** in the tray menu ends the process (`app.exit(0)`). Nothing but the keyring entries outlives the process: the cookies, the cached passphrase, the request IDs and the UUIDs are in memory only. The next launch starts again at step 2.

## Related

- [Modes](modes.md)
- [Startup sequence](startup-sequence.md)
- [Application state](application-state.md)
- [Services](../services/README.md)
- [Security](../security/README.md)
