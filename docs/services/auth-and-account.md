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

## auth_service

All functions take `app: &AppHandle` (except `mark_signed_in` and `after_logout`) and `state: &AppState`.

### send_account_kit

Deliver the account (metadata and armored private key) to the Background webview.

```rust
pub fn send_account_kit(app: &AppHandle, state: &AppState)
```

- Triggered by `passbolt.background.listener-ready`, sent by Background once its listener is mounted.
- Reads `state.credentials` first and falls back to `KeyringService::default()`; a value read from the keyring is written back to the cache.
- Builds an `IpcMessage` on topic `passbolt.account.set-current` with a fresh UUID v4 `requestId`, registers that ID with `state.ipc.add_request_id(id, WebviewOrigin::Rendered)`, then calls `handlers::forward_to_background`.
- Does nothing (debug log) when either the metadata or the secret is missing, which is the case in import mode.

The payload uses the serde names of the models:

```json
{
  "topic": "passbolt.account.set-current",
  "requestId": "<UUID>",
  "withMultipleParam": false,
  "message": {
    "accountMetaData": {
      "domain": "https://passbolt.example.com",
      "user_id": "<UUID>",
      "username": "ada@passbolt.example.com",
      "first_name": "Ada",
      "last_name": "Lovelace",
      "security_token": { "code": "ABC", "color": "#ff0000", "textcolor": "#ffffff" },
      "server_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----...",
      "user_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----...",
      "theme": "default",
      "locale": "en-UK"
    },
    "accountSecret": {
      "user_id": "<UUID>",
      "user_private_armored_key": "-----BEGIN PGP PRIVATE KEY BLOCK-----..."
    }
  }
}
```

Because the request ID is registered, the reply Background sends on that ID is claimed by `handle_response_forward` and reaches Rendered.

### after_login

Process a successful sign-in.

```rust
pub fn after_login(app: &AppHandle, state: &AppState, passphrase: Option<&str>)
```

- Triggered by `passbolt.auth.after-login` from Background. `handle_after_login` reads the passphrase as the JSON string in `message`.
- Calls `mark_signed_in`, stores the passphrase with `state.auth.set_passphrase` (wrapped in `Zeroizing`), then calls `redirect_to_workspace`.

### require_mfa

Process a sign-in that needs a second factor. See [MFA](mfa.md) for the full flow.

```rust
pub fn require_mfa(app: &AppHandle, state: &AppState, request: &MfaRequest)
```

- Triggered by `passbolt.auth.redirect-to-mfa`. A payload that fails to parse becomes `MfaRequest { passphrase: None, provider: "totp" }`.
- Calls `mark_signed_in` and hides the tray popup (the MFA page is shown in the main window, and the popup may have been where the user signed in).
- Caches the passphrase, injects the cookie jar into the Rendered webview with `cookie_service::inject_cookies_into_webview`, sets `navigation.set_mfa_active(true)`, then navigates Rendered to `mfa_service::build_mfa_url(domain, provider)`.

### logout

End a session the user closed.

```rust
pub fn logout(app: &AppHandle, state: &AppState)
```

- Triggered by `passbolt.auth.logout` from Background, by the **Lock** item of the tray menu (`tray_service::handle_menu_event`), and by `handle_session_expiry` when Rendered is redirected to a path ending in `/auth/login`.
- Calls `redirect_to_auth`, which navigates both webviews to `AppMode::Auth`; `navigate_both_webviews` clears `state.cookies` on the way into `Auth`.
- Keeps the `CredentialCache`: the auth screen needs the account metadata and key.
- Does not reload the tray popup, and sends no request to the server: the **Lock** item only unloads the Background pages and drops the cookie jar.

### after_logout

Prepare for a session the server expired.

```rust
pub fn after_logout(state: &AppState)
```

- Triggered by `passbolt.auth.after-logout`. Only sets the mode to `AppMode::Auth`; `handle_after_logout` then forwards the event to Rendered with `buffer_or_forward_to_rendered`.
- When the user clicks **Sign in** in the dialog, Rendered sends `passbolt.tab.reload` and the reload lands on the auth bundles.

### redirect_to_workspace

```rust
pub fn redirect_to_workspace(app: &AppHandle, state: &AppState)
```

Calls `state.reset_for_navigation()`, sets `AppMode::Workspace`, and navigates **only Background** to `index-workspace.html`. Rendered follows later, in `deliver_cached_passphrase`, once workspace Background signals ready.

It also navigates the tray popup to its own `index-tray.html` again. The popup bundle is the same in every mode, but `ExtQuickAccess` picks its first screen once, at mount: reloading it lets it re-check the sign-in and open on the home screen.

### redirect_to_auth

```rust
pub fn redirect_to_auth(app: &AppHandle, state: &AppState)
```

Delegates to `navigation_service::navigate_both_webviews(app, state, AppMode::Auth)`.

### navigate_rendered

```rust
pub fn navigate_rendered(app: &AppHandle, state: &AppState)
```

Builds the Rendered URL for the current mode and navigates in a `tauri::async_runtime::spawn` task, so the IPC thread is not blocked while the main thread runs pending JavaScript evaluations.

### deliver_cached_passphrase

```rust
pub fn deliver_cached_passphrase(app: &AppHandle, state: &AppState)
```

- Called by `handle_background_ready` on every `passbolt.background.is-ready`.
- If `state.auth.take_passphrase()` returns a value (one-shot), copies it into a `serde_json::Value::String` and sends it to Background on `passbolt.background.store-passphrase` with a fresh, unregistered `requestId`, then calls `navigate_rendered`. The `Zeroizing` value is wiped when the function returns; the JSON copy is not.
- Without a cached passphrase it does nothing, which is the case in import and auth modes.

### handle_session_expiry and handle_mfa_completed

| Function | Called by | Does |
|---|---|---|
| `handle_session_expiry(app, state)` | `rendered_navigation_starting`, on a refused navigation to `/auth/login` | `logout`. |
| `handle_mfa_completed(app, state)` | `rendered_navigation_starting` and `navigation_service::handle_mfa_completed_from_page_load` | Sets `mfa_active` to false, `redirect_to_workspace`, then copies the webview cookies into `CookieState` in an async task. See [MFA](mfa.md). |

### mark_signed_in

```rust
pub fn mark_signed_in(state: &AppState)
```

Sets `navigation.import_pending` to false. From then on, a sign-in failure no longer removes the account.

## The passphrase relay

The workspace Background is a new page, so it cannot reuse the passphrase the auth Background verified. Rust carries it across the navigation, in memory only.

```mermaid
sequenceDiagram
    participant BA as Background auth
    participant R as Rust
    participant BW as Background workspace
    participant RV as Rendered
    BA->>R: passbolt.auth.after-login + passphrase
    R->>R: auth.set_passphrase, mode = Workspace
    R->>BW: navigate to index-workspace.html
    BW->>R: passbolt.background.is-ready
    R->>R: auth.take_passphrase
    R->>BW: passbolt.background.store-passphrase
    R->>RV: navigate to index-workspace.html
```

## account_service

### save_account

Persist an account received from the import flow.

```rust
pub fn save_account(
    app: &AppHandle,
    state: &AppState,
    raw_payload: &serde_json::Value,
    ipc_request_id: Option<&str>,
) -> Result<(), String>
```

- Triggered by `passbolt.background.save-account` (a reserved topic: Rendered may not send it).
- Unwraps a single-element array with `unwrap_ipc_array`, then parses `AccountMetadata` from `accountMetaData`, `account_meta_data` or the payload itself, and `AccountSecret` from `accountSecret`, `account_secret` or the payload itself.
- Writes both with `KeyringService::create_account`.
- Updates state: `credentials.set_metadata`, `credentials.set_secret`, `navigation.set_trusted_domain(metadata.domain)`, `cookies.clear()`, `navigation.set_mode(AppMode::Auth)`, `navigation.set_import_pending(true)`.
- If the payload carries a `requestId` field, registers it with `ipc.add_pending_request(request_id, "passbolt.background.save-account")`. `handle_background_ready` resolves it later with an `IpcMessage::success` to Rendered, so the import promise settles only when the auth Background has booted.
- Navigates both webviews to `index-auth.html`.

The `ipc_request_id` parameter is not used inside the function. The caller, `handle_save_account`, uses the envelope `requestId` to send `IpcMessage::error` to Rendered when the function returns one of these errors:

| Error string | Cause |
|---|---|
| `Failed to parse account metadata` | No shape matched `AccountMetadata`. |
| `Failed to parse account secret` | No shape matched `AccountSecret`. |
| `Failed to save account: ...` | The keyring write failed (`AppError::CredentialError` or serialization). |

:::caution
That envelope `requestId` is the ID of Background's own message, not one Rendered registered: no Rendered listener waits for it, so the error reaches nobody and the import screen keeps waiting. The `requestId` field inside the payload, the one Rendered waits for, is only resolved on success.
:::

### can_rollback_import

```rust
pub fn can_rollback_import(state: &AppState) -> bool
```

Returns `state.navigation.is_import_pending()`.

### rollback_import

Remove an account whose first sign-in failed.

```rust
pub fn rollback_import(app: &AppHandle, state: &AppState)
```

- Triggered by `passbolt.background.authentication-error`.
- Background reports every sign-in failure, a mistyped passphrase included, so the function returns early (warning log) unless an import is pending.
- Otherwise: clears `import_pending`, calls `KeyringService::remove_account` (a failure is only logged), clears the trusted domain, calls `reset_for_navigation`, sets `AppMode::Import` and navigates both webviews to `index-import.html`.

```mermaid
stateDiagram-v2
    [*] --> Import: no account in keyring
    [*] --> Auth: account in keyring
    Import --> Auth: save-account, import_pending = true
    Auth --> Import: authentication-error while import_pending
    Auth --> Workspace: after-login
    Auth --> MFA: redirect-to-mfa
    MFA --> Workspace: MFA completed
    Workspace --> Auth: logout, tray Lock, or after-logout then tab.reload
```

`MFA` is not an `AppMode`: the mode stays `Auth` while `navigation.mfa_active` is true.

## Tests

| Test file | What it checks |
|---|---|
| `src-tauri/tests/services/background_topic.rs` | Passphrase extraction and one-shot relay, mode switches after login and logout, `authentication_error_keeps_an_established_account`, `authentication_error_rolls_back_a_pending_import`, `successful_sign_in_ends_the_pending_import`. |
| `src-tauri/tests/state/app_state.rs` | `passphrase_is_consumed_on_take`, `import_pending_lifecycle`, `trusted_domain_lifecycle`. |
| `src-tauri/tests/state/auth_state.rs` | The one-shot `AuthState` passphrase. |

These tests drive `AppState` directly; none of them creates an `AppHandle`.

## Related

- [MFA](mfa.md): the second-factor branch of `require_mfa`.
- [Keyring and credentials](keyring-and-credentials.md): where `save_account` writes.
- [Application state](state.md): `AuthState`, `NavigationState`, `IpcState`.
- [IPC](../ipc/README.md): the ready handshake and buffering around these calls.
