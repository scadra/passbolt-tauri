---
title: Application state
sidebar_position: 8
---

# Application state

This page lists every piece of state the Rust core keeps in memory, who writes it, who reads it, and how it is locked.

## AppState

`AppState` (`src-tauri/src/state/app_state.rs`) is created once by `.manage(AppState::default())` in `main.rs`. Handlers get it with `app.state::<AppState>()`.

```rust title="src-tauri/src/state/app_state.rs"
pub struct AppState {
    pub ipc: IpcState,
    pub navigation: NavigationState,
    pub auth: AuthState,
    pub cookies: CookieState,
    pub credentials: CredentialCache,
    pub http_client: reqwest::Client,
}
```

| Field | Type | Content |
|---|---|---|
| `ipc` | `IpcState` | IPC correlation: request IDs, pending requests, buffered messages. |
| `navigation` | `NavigationState` | Mode, readiness, trusted domain, UUIDs, MFA and import flags. |
| `auth` | `AuthState` | The passphrase, between login and workspace. |
| `cookies` | `CookieState` | Session cookies of the trusted domain. |
| `credentials` | `CredentialCache` | Copy of the keyring entries. |
| `http_client` | `reqwest::Client` | Shared HTTP client built by `http_fetch_service::build_http_client()`. It reuses connections and only follows redirections that stay on the origin that answered. |

`AppState::reset_for_navigation()` calls `navigation.reset_ready_flags()` and `ipc.clear_pending_messages()`. Every mode switch calls it.

## Locking

- Every field is guarded by its own `std::sync::Mutex`, inside the sub-state. `AppState` itself has no lock.
- Each method takes the lock, reads or writes, and releases it before returning. Getters return clones, so no lock is held across calls or across `await`.
- Locks are taken with `.lock().unwrap()`: a poisoned mutex panics, and the release profile has `panic = "abort"`.
- `CookieState` wraps its map in `Arc<Mutex<...>>` and derives `Clone`, so tasks spawned for HTTP requests and cookie extraction get a cheap handle to the same store.
- `CredentialCache` puts metadata and secret under one mutex, so `clear()` is atomic.

## NavigationState

`src-tauri/src/state/navigation_state.rs`. Every field is a `Mutex`.

| Field | Type, default | Written by | Read by |
|---|---|---|---|
| `background_ready` | `bool`, `false` | `handle_background_ready` (true), `reset_ready_flags` (false) | `handle_rendered_ready`, `buffer_or_forward_to_rendered` |
| `rendered_ready` | `bool`, `false` | `handle_rendered_ready` (true), `reset_ready_flags` | `handle_background_ready` |
| `background_page_loaded` | `bool`, `false` | `on_page_load` of Background, `reset_ready_flags` | `forward_to_background` |
| `rendered_page_loaded` | `bool`, `false` | `on_page_load` of Rendered, `reset_ready_flags` | `forward_to_rendered` |
| `current_mode` | `AppMode`, `Import` | `determine_initial_mode`, `save_account` (Auth), `rollback_import` (Import), `redirect_to_workspace` (Workspace), `navigate_both_webviews`, `after_logout` (Auth) | `navigate_to_current_mode`, `navigate_rendered` |
| `trusted_domain` | `Option<String>`, `None` | `determine_initial_mode`, `save_account`; cleared by `rollback_import` | `ProtocolService` (CSP `img-src`), navigation guard, MFA, cookies, HTTP proxy |
| `isolation_schema` | `Option<String>`, `None` | `setup` in `main.rs` | Not read: `ProtocolService` keeps its own copy |
| `background_uuid` | `String`, random UUID v4 | Never after creation | `ProtocolService`, `build_webview_url`, Background guard |
| `rendered_uuid` | `String`, random UUID v4 | Never after creation | `ProtocolService`, `build_webview_url`, Rendered guard |
| `mfa_active` | `bool`, `false` | `require_mfa` (true), `handle_mfa_completed_from_page_load` (false), `reset_ready_flags` (false) | Rendered guard, `on_page_load` of Rendered |
| `import_pending` | `bool`, `false` | `save_account` (true), `auth_service::mark_signed_in` (false), `rollback_import` (false) | `account_service::can_rollback_import` |

`reset_ready_flags()` sets the four readiness flags and `mfa_active` to `false`.
