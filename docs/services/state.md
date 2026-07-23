---
title: Application state
sidebar_position: 11
---

# Application state

This page is a field-by-field reference of `AppState`, the thread-safe state every service reads and writes.

`AppState` lives in `src-tauri/src/state/app_state.rs`. `main.rs` registers it with `.manage(AppState::default())`, and handlers reach it with `app.state::<AppState>()`.

```rust
pub struct AppState {
    pub ipc: IpcState,
    pub navigation: NavigationState,
    pub auth: AuthState,
    pub cookies: CookieState,
    pub credentials: CredentialCache,
    pub http_client: reqwest::Client,
}
```

| Field | File | Holds |
|---|---|---|
| `ipc` | `state/ipc_state.rs` | Request IDs, pending requests, buffered messages. |
| `navigation` | `state/navigation_state.rs` | Mode, ready flags, trusted domain, webview UUIDs, MFA and import flags. |
| `auth` | `state/auth_state.rs` | The passphrase during the auth to workspace transition. |
| `cookies` | `state/cookie_state.rs` | The session cookie jar. |
| `credentials` | `state/credential_cache.rs` | The account metadata and secret read from the keyring. |
| `http_client` | `services/http_fetch_service.rs` | The shared `reqwest::Client` with the same-origin redirect policy. |

Each sub-state guards its fields with `std::sync::Mutex`, one per field except `CredentialCache` (one for both). No lock is held across an `await`.

### reset_for_navigation

```rust
pub fn reset_for_navigation(&self)
```

Calls `navigation.reset_ready_flags()` and `ipc.clear_pending_messages()`. Every mode transition goes through it: `redirect_to_workspace`, `navigate_both_webviews`, `rollback_import`.

## AppMode

`state/app_mode.rs`: `Import`, `Auth`, `Workspace`. The default mode is `Import`; `main.rs` sets the boot mode from the keyring.
