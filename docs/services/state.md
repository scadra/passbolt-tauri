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

## IpcState

| Field | Type | Purpose |
|---|---|---|
| `request_ids` | `Mutex<HashMap<String, Instant>>` | Requests from Rendered (and `send_account_kit`) awaiting a Background response. |
| `background_request_ids` | `Mutex<HashMap<String, Instant>>` | Requests from Background (passphrase prompt, move strategy) awaiting the user's answer in Rendered. |
| `pending_requests` | `Mutex<HashMap<String, String>>` | Request ID to original topic, for responses that need post-processing. |
| `pending_messages` | `Mutex<Vec<IpcMessage>>` | Messages for Rendered buffered while it is not ready. |

`REQUEST_ID_TTL_SECONDS` is 1800 (30 minutes): long imports, shares and group updates can take minutes.

| Method | Description |
|---|---|
| `add_request_id(id)` | Removes expired IDs, then registers `id` with the current time. |
| `proceed_request_id(id) -> bool` | One-shot removal; true if it was present. |
| `claim_response(id) -> Option<ClaimedResponse>` | `proceed_request_id`, then removes and returns the pending topic in `ClaimedResponse { original_topic }`. `None` for an unknown, expired or already answered ID. |
| `add_background_request_id(id)` | Removes expired entries, then registers. |
| `proceed_background_request_id(id) -> bool` | One-shot removal. |
| `add_pending_request(request_id, topic)` | Used for `passbolt.rbacs.find-me` and `passbolt.background.save-account`. |
| `has_pending_request`, `get_pending_request`, `remove_pending_request` | Lookups, used by tests. |
| `take_pending_request_by_topic(topic) -> Option<String>` | Removes the first entry whose value is `topic` and returns its request ID. Used to resolve the save-account promise. |
| `push_pending_message(msg)`, `drain_pending_messages()`, `clear_pending_messages()` | The Rendered buffer. |

`ClaimedResponse` is re-exported from `state/mod.rs`. The routing that uses these methods is described in [IPC](../ipc/README.md).
