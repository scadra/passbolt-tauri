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
