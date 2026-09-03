---
title: Application state
sidebar_position: 11
---

# Application state

This page is a field-by-field reference of `AppState`, the thread-safe state every service reads and writes.

`AppState` lives in `src-tauri/src/state/app_state.rs`. `main.rs` registers it with `.manage(AppState::default())`, and handlers reach it with `app.state::<AppState>()`. Each part has its own module in `src-tauri/src/state/`.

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
| `ipc` | `state/ipc_state.rs` | Request IDs tagged with their `WebviewOrigin`, pending requests, buffered messages for Rendered and for the tray. |
| `navigation` | `state/navigation_state.rs` | Mode, ready and page-loaded flags, trusted domain, the three webview UUIDs, MFA and import flags. |
| `auth` | `state/auth_state.rs` | The passphrase during the auth to workspace transition. |
| `cookies` | `state/cookie_state.rs` | The session cookie jar. |
| `credentials` | `state/credential_cache.rs` | The account metadata and secret read from the keyring. |
| `http_client` | built by `http_fetch_service::build_http_client` | The shared `reqwest::Client` with the same-origin redirect policy. |

## Locks

The sub-states use the poison-free wrappers of `src-tauri/src/utils/sync.rs`, not `std::sync` directly:

| Wrapper | API | Behaviour |
|---|---|---|
| `utils::sync::RwLock<T>` | `read()`, `write()` return the guard | A lock poisoned by a panic is recovered with `into_inner()`, so one panic does not freeze every later access. |
| `utils::sync::Mutex<T>` | `lock()` returns the guard | Same recovery. |

| Sub-state | Lock |
|---|---|
| `NavigationState` | One `RwLock` per field. |
| `IpcState` | `RwLock` for `request_ids` and `pending_requests` (read on lookups); `Mutex` for `background_request_ids`, `pending_messages` and `pending_messages_tray`, where every access writes. |
| `CookieState` | `Arc<RwLock<HashMap<String, String>>>`, so a clone shares the jar. |
| `CredentialCache` | One `RwLock<Inner>` for both fields. |
| `AuthState` | `std::sync::Mutex<Option<Zeroizing<String>>>`, locked with `.lock().unwrap()`: the only part that still uses `std::sync` and can panic on a poisoned lock. |

`IpcState::cleanup_expired_request_ids` and `take_pending_request_by_topic` scan under a read guard, drop it, then take the write guard and check again: `RwLock` has no upgrade. The cleanup takes `request_ids` before `pending_requests`; keep that lock order. No guard is held across an `await`.

### reset_for_navigation

```rust
pub fn reset_for_navigation(&self)
```

Calls `navigation.reset_ready_flags()`, `ipc.clear_pending_messages()` and `ipc.clear_pending_messages_tray()`. Every mode transition goes through it: `redirect_to_workspace`, `navigate_both_webviews`, `rollback_import`.

## AppMode

`state/app_mode.rs`: `Import`, `Auth`, `Workspace` and `Tray`. `Tray` is used only for the URL and the bundle of the tray popup; the main pair never loads it and `current_mode` never holds it. The default mode is `Import`; `main.rs` sets the boot mode from the keyring.

:::note
`src-tauri/src/models/app_mode.rs`, `models/index_context.rs` and `models/webview_target.rs` are copies of older types. `models/mod.rs` does not declare them, so they are not compiled; the live types are in `state/app_mode.rs` and `services/local_folder_service.rs`.
:::

## IpcState

| Field | Type | Purpose |
|---|---|---|
| `request_ids` | `RwLock<HashMap<String, RequestEntry>>` | Requests from Rendered or the tray (and `send_account_kit`) awaiting a Background response. `RequestEntry` holds `created_at` and `origin: WebviewOrigin`. |
| `background_request_ids` | `Mutex<HashMap<String, Instant>>` | Requests from Background (passphrase prompt, move strategy) awaiting the user's answer in Rendered. |
| `pending_requests` | `RwLock<HashMap<String, String>>` | Request ID to original topic, for responses that need post-processing. |
| `pending_messages` | `Mutex<Vec<IpcMessage>>` | Messages for Rendered buffered while it is not ready. |
| `pending_messages_tray` | `Mutex<Vec<IpcMessage>>` | Storage sync messages for the tray popup buffered while it is not ready. |

`WebviewOrigin` is `Rendered` or `Tray`: the channel a request came from, so that its response goes back on `rendered-ipc-forward` or `tray-ipc-forward`. `REQUEST_ID_TTL_SECONDS` is 1800 (30 minutes): long imports, shares and group updates can take minutes.

| Method | Description |
|---|---|
| `add_request_id(id, origin)` | Removes expired IDs (and their pending topic), then registers `id` with the current time and its origin. |
| `proceed_request_id(id) -> Option<WebviewOrigin>` | One-shot removal; the origin if it was present. |
| `claim_response(id) -> Option<ClaimedResponse>` | `proceed_request_id`, then removes the pending topic. Returns `ClaimedResponse { origin, original_topic }`, or `None` for an unknown, expired or already answered ID. |
| `add_background_request_id(id)` | Removes expired entries, then registers. |
| `proceed_background_request_id(id) -> bool` | One-shot removal. |
| `add_pending_request(request_id, topic)` | Used for `passbolt.rbacs.find-me` and `passbolt.background.save-account`. |
| `has_pending_request`, `get_pending_request`, `remove_pending_request` | Lookups, used by tests. |
| `take_pending_request_by_topic(topic) -> Option<String>` | Removes the first entry whose value is `topic` and returns its request ID. Used to resolve the save-account promise. |
| `push_pending_message`, `drain_pending_messages`, `clear_pending_messages` | The Rendered buffer. |
| `push_pending_message_tray`, `drain_pending_messages_tray`, `clear_pending_messages_tray` | The tray buffer. |

`ClaimedResponse` is re-exported from `state/mod.rs`. The routing that uses these methods is described in [IPC](../ipc/README.md).

## NavigationState

| Field | Default | Set by |
|---|---|---|
| `background_ready` | false | `handle_background_ready` |
| `rendered_ready` | false | `handle_rendered_ready` |
| `tray_ready` | false | `tray_handlers::handle_tray_ready` |
| `background_page_loaded` | false | `on_page_load` of Background |
| `rendered_page_loaded` | false | `on_page_load` of Rendered |
| `current_mode` | `Import` | `main.rs`, `auth_service`, `account_service`, `navigation_service` |
| `trusted_domain` | `None` | `main.rs` and `save_account` (from `metadata.domain`); cleared by `rollback_import` |
| `isolation_schema` | `None` | `main.rs`, from `context.pattern()` |
| `background_uuid`, `rendered_uuid`, `tray_uuid` | a UUID v4 each | at construction, never changed |
| `mfa_active` | false | `require_mfa` (true), `auth_service::handle_mfa_completed` and `reset_ready_flags` (false) |
| `import_pending` | false | `save_account` (true), `mark_signed_in` and `rollback_import` (false) |

Each field has a getter and a setter (`is_*`/`set_*`, `get_*`/`set_*`). `reset_ready_flags()` sets the three ready flags, both page-loaded flags and `mfa_active` to false.

The `*_ready` flags mean the JavaScript app has mounted its listeners. The `*_page_loaded` flags mean the native webview finished loading the page, which makes `emit_to` safe on macOS. The tray popup has no page-loaded flag.

## AuthState

| Method | Description |
|---|---|
| `set_passphrase(passphrase: String)` | Stores it as `Zeroizing<String>`, replacing any previous one. |
| `take_passphrase() -> Option<Zeroizing<String>>` | One-shot: the value is moved out and wiped when the caller drops it. |

The passphrase is written by `after_login` and `require_mfa` and read by `deliver_cached_passphrase`. It is never persisted.

## CookieState and CredentialCache

Documented with their services:

- `CookieState` in [HTTP fetch and cookies](http-fetch-and-cookies.md).
- `CredentialCache` in [Keyring and credentials](keyring-and-credentials.md).

## Who writes what

| Service | `ipc` | `navigation` | `auth` | `cookies` | `credentials` |
|---|---|---|---|---|---|
| `rendered_topic_service` | `add_request_id`, `proceed_background_request_id` | ready flags (through handlers) | none | none | none |
| `background_handlers` | `claim_response`, `add_background_request_id`, `take_pending_request_by_topic` | `background_ready` | take (through `auth_service`) | none | `replace_private_key` |
| `auth_service` | `add_request_id` | mode, `mfa_active`, `import_pending`, reset | set, take | read (inject) | read, fill from keyring |
| `account_service` | `add_pending_request` | domain, mode, `import_pending`, reset | none | `clear` | set |
| `navigation_service` | clear (reset) | mode, reset | none | `clear` when entering `Auth` | none |
| `http_fetch_service` | none | read domain | none | read, write | none |
| `cookie_service` | none | none | none | read, write | none |
| `protocol_service` | none | read UUIDs and domain | none | none | none |

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/state/app_state.rs` | 14 tests: one-shot request IDs, pending request lifecycle, ordered drain, passphrase take, modes, trusted domain, `reset_for_navigation`, `import_pending`, `claim_response` with and without topic, unknown request, one-shot Background requests, the two request directions kept apart. |
| `src-tauri/tests/state/ipc_state.rs` | 16 tests: request IDs, origin kept per request, pending requests, `take_pending_request_by_topic` including the rescan, the Rendered buffer. |
| `src-tauri/tests/state/navigation_state.rs` | 20 tests: ready and page-loaded flags, modes, trusted domain, isolation schema, UUIDs, MFA flag. |
| `src-tauri/tests/state/auth_state.rs` | 6 tests on the one-shot passphrase. |
| `src-tauri/tests/state/cookie_state.rs` | 8 tests, see [HTTP fetch and cookies](http-fetch-and-cookies.md). |
| `src-tauri/tests/state/credential_cache.rs` | 18 tests, see [Keyring and credentials](keyring-and-credentials.md). |
| `src-tauri/tests/utils/sync.rs` | 4 tests: concurrent readers, writer exclusion, recovery from a poisoned lock on read and on write. |

## Related

- [IPC](../ipc/README.md): how `IpcState` correlates requests and responses.
- [Authentication and account](auth-and-account.md): the mode transitions.
- [Models](models.md): `IpcMessage`, buffered in `pending_messages`.
