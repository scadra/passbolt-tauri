---
title: Application state
sidebar_position: 8
---

# Application state

This page lists every piece of state the Rust core keeps in memory, who writes it, who reads it, and how it is locked.

## AppState

`AppState` (`src-tauri/src/state/app_state.rs`) is created once by `.manage(AppState::default())` in `main.rs`. Handlers get it with `app.state::<AppState>()`. It is split into one module per concern under `src-tauri/src/state/`:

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

| Field | Module | Content |
|---|---|---|
| `ipc` | `ipc_state.rs` | IPC correlation: request IDs with their origin, pending requests, buffered messages for Rendered and for the tray popup. |
| `navigation` | `navigation_state.rs` | Mode, readiness of the three webviews, trusted domain, UUIDs, MFA and import flags. |
| `auth` | `auth_state.rs` | The passphrase, between login and workspace. |
| `cookies` | `cookie_state.rs` | Session cookies of the trusted domain. |
| `credentials` | `credential_cache.rs` | Copy of the keyring entries. |
| `http_client` | `http_fetch_service::build_http_client()` | Shared `reqwest::Client`. It reuses connections and only follows redirections that stay on the origin that answered. |

`app_mode.rs` holds the `AppMode` enum: `Import`, `Auth`, `Workspace`, and `Tray`, used only by the tray popup to pick `index-tray.html`, its stylesheet and its CSP.

`AppState::reset_for_navigation()` calls `navigation.reset_ready_flags()`, `ipc.clear_pending_messages()` and `ipc.clear_pending_messages_tray()`. Every mode switch calls it.

## Locking

- The sub-states use the poison-free wrappers of `src-tauri/src/utils/sync.rs`: `Mutex` and `RwLock` around `std::sync`, whose `lock()`, `read()` and `write()` return the guard directly and recover the data of a poisoned lock instead of panicking.
- `RwLock` guards the fields that are read more than written (every field of `NavigationState`, `CredentialCache`, `CookieState`, `request_ids` and `pending_requests`). `Mutex` guards the buffers, where every access writes (`pending_messages`, `pending_messages_tray`, `background_request_ids`).
- `AuthState` is the exception: it uses `std::sync::Mutex` with `.lock().unwrap()`, which panics on a poisoned lock.
- Each method takes the lock, reads or writes, and releases it before returning. Getters return clones, so no lock is held across calls or across `await`. When a method reads then writes the same `RwLock`, it drops the read guard first (`cleanup_expired_request_ids`, `take_pending_request_by_topic`): an `RwLock` cannot upgrade a guard.
- `CookieState` wraps its map in `Arc<RwLock<...>>` and derives `Clone`, so tasks spawned for HTTP requests and cookie extraction get a cheap handle to the same store.
- `CredentialCache` puts metadata and secret under one `RwLock`, so `clear()` is atomic.

The rules are also in `.claude/rules/prefer-rwlock.md` and `.claude/rules/no-await-while-holding-lock.md`.

## NavigationState

`src-tauri/src/state/navigation_state.rs`. Every field is an `RwLock`.

| Field | Type, default | Written by | Read by |
|---|---|---|---|
| `background_ready` | `bool`, `false` | `handle_background_ready` (true), `reset_ready_flags` (false) | `handle_rendered_ready`, `handle_tray_ready`, `buffer_or_forward_to_rendered` |
| `rendered_ready` | `bool`, `false` | `handle_rendered_ready` (true), `reset_ready_flags` | `handle_background_ready` |
| `tray_ready` | `bool`, `false` | `handle_tray_ready` (true), `reset_ready_flags` | `handle_background_ready`, `buffer_or_forward_to_rendered` |
| `background_page_loaded` | `bool`, `false` | `on_page_load` of Background, `reset_ready_flags` | `forward_to_background` |
| `rendered_page_loaded` | `bool`, `false` | `on_page_load` of Rendered, `reset_ready_flags` | `forward_to_rendered` |
| `current_mode` | `AppMode`, `Import` | `determine_initial_mode`, `save_account` (Auth), `rollback_import` (Import), `redirect_to_workspace` (Workspace), `navigate_both_webviews`, `after_logout` (Auth) | `navigate_to_current_mode`, `navigate_rendered` |
| `trusted_domain` | `Option<String>`, `None` | `determine_initial_mode`, `save_account`; cleared by `rollback_import` | `ProtocolService` (CSP `img-src`), navigation guard, MFA, cookies, HTTP proxy |
| `isolation_schema` | `Option<String>`, `None` | `setup` in `main.rs` | Not read: `ProtocolService` keeps its own copy |
| `background_uuid`, `rendered_uuid`, `tray_uuid` | `String`, random UUID v4 each | Never after creation | `ProtocolService`, `build_webview_url`, the navigation guards, `create_tray_popup`, `redirect_to_workspace` |
| `mfa_active` | `bool`, `false` | `require_mfa` (true), `handle_mfa_completed` (false), `reset_ready_flags` (false) | Rendered guard, `on_page_load` of Rendered |
| `import_pending` | `bool`, `false` | `save_account` (true), `auth_service::mark_signed_in` (false), `rollback_import` (false) | `account_service::can_rollback_import` |

`reset_ready_flags()` sets the five readiness and page-loaded flags and `mfa_active` to `false`. It resets `tray_ready` because `redirect_to_workspace` reloads the popup.

## IpcState

`src-tauri/src/state/ipc_state.rs`.

| Field | Type | Role |
|---|---|---|
| `request_ids` | `RwLock<HashMap<String, RequestEntry>>` | Request IDs of Rendered or the tray popup awaiting a response from Background. `RequestEntry` holds `created_at` and the `WebviewOrigin` (`Rendered` or `Tray`). |
| `background_request_ids` | `Mutex<HashMap<String, Instant>>` | Request IDs of Background awaiting the user's answer in Rendered (passphrase prompt, move strategy). |
| `pending_requests` | `RwLock<HashMap<String, String>>` | Request ID to original topic, for responses Rust must post-process or resolve itself. |
| `pending_messages` | `Mutex<Vec<IpcMessage>>` | Messages for Rendered held until it is ready. |
| `pending_messages_tray` | `Mutex<Vec<IpcMessage>>` | Storage messages for the tray popup held until it is ready. |

| Method | Called by | Effect |
|---|---|---|
| `add_request_id(id, origin)` | `RenderedTopicService::handle` for each message with a valid `requestId`, with the origin of its listener; `send_account_kit`, with `Rendered` | Inserts the ID with `Instant::now()` and its origin, after removing IDs older than `REQUEST_ID_TTL_SECONDS` (1800 seconds) and their `pending_requests` entries. |
| `proceed_request_id` | `claim_response` | Removes the ID, returns its origin if it was there. |
| `claim_response` | `handle_response_forward` | One-shot: consumes the ID and its `pending_requests` entry, returns `ClaimedResponse { origin, original_topic }`, or `None` for an unknown, expired or answered ID. |
| `add_background_request_id` | `handle_request_to_rendered` | Same TTL clean-up, then insert. |
| `proceed_background_request_id` | `RenderedTopicService::handle`, for `WebviewOrigin::Rendered` only | Consumes the ID when Rendered answers. |
| `add_pending_request` | `handle_rbac_request` (`RbacTopics::FIND_ME`), `save_account` (`passbolt.background.save-account`) | Remembers the topic of a request. |
| `take_pending_request_by_topic` | `handle_background_ready` | Removes and returns the first request ID registered for a topic. |
| `push_pending_message`, `drain_pending_messages`, `clear_pending_messages` | `forward_to_rendered`, `buffer_or_forward_to_rendered`, `handle_rendered_ready`, `reset_for_navigation` | Buffer of Rendered. |
| `push_pending_message_tray`, `drain_pending_messages_tray`, `clear_pending_messages_tray` | `buffer_or_forward_to_rendered`, `handle_tray_ready`, `reset_for_navigation` | Buffer of the tray popup. |

`has_pending_request`, `get_pending_request` and `remove_pending_request` also exist and are not called outside the tests. How these collections make the request/response protocol work is explained in the [IPC section](../ipc/README.md).

## AuthState

`src-tauri/src/state/auth_state.rs` holds one field, `passphrase: Mutex<Option<Zeroizing<String>>>` (`std::sync::Mutex`).

| Method | Called by |
|---|---|
| `set_passphrase` | `auth_service::after_login`, `auth_service::require_mfa` |
| `take_passphrase` | `auth_service::deliver_cached_passphrase`, one-shot |

The passphrase lives here only between the login in auth mode and the boot of the workspace Background. It is never written to disk, and `Zeroizing` wipes it when dropped, including the copy `take_passphrase` returns.

## CookieState

`src-tauri/src/state/cookie_state.rs` holds `cookies: Arc<RwLock<HashMap<String, String>>>`, name to value. It lives in memory only.

| Method | Called by |
|---|---|
| `set_cookie` | `http_fetch_service` (from `Set-Cookie` of the trusted domain), `cookie_service::extract_cookies_from_webview` (after MFA) |
| `get_cookie` | `cookie_service`, for `passbolt.background.get-cookie` |
| `get_all_cookies` | `cookie_service::inject_cookies_into_webview`, before MFA |
| `to_cookie_header` | `http_fetch_service`, for requests to the trusted domain |
| `clear` | `navigate_both_webviews` when the target mode is `Auth` (logout, Lock, session expiry, reload in auth), `account_service::save_account` |

## CredentialCache

`src-tauri/src/state/credential_cache.rs` holds `inner: RwLock<Inner>` with `metadata: Option<AccountMetadata>` and `secret: Option<AccountSecret>`. It avoids reading the keyring again, which on macOS can show a Keychain prompt.

| Method | Called by |
|---|---|
| `set_metadata`, `set_secret` | `determine_initial_mode`, `account_service::save_account`, `auth_service::send_account_kit` (after a keyring read) |
| `get_metadata`, `get_secret` | `auth_service::send_account_kit` |
| `with_secret` | Borrow the secret without cloning it, under the read guard. |
| `replace_private_key` | `handle_rotate_key`, after the keyring was updated |
| `clear` | Available; logout keeps the cache, because the auth screen needs the account. |

`AccountSecret` implements `ZeroizeOnDrop`: replacing or clearing the secret, or dropping a clone, wipes the private key from memory.

## What survives what

| Data | Mode switch | Logout or Lock | Quit |
|---|---|---|---|
| UUIDs | Kept | Kept | Lost: new ones next run |
| Mode | Changed | Set to `Auth` | Re-computed from the keyring |
| Trusted domain | Kept | Kept | Re-read from the keyring |
| Ready and page-loaded flags | Reset | Reset | Lost |
| `pending_messages`, `pending_messages_tray` | Emptied | Emptied | Lost |
| Request IDs | Kept until answered or 30 minutes old | Same | Lost |
| Passphrase in `AuthState` | Taken by the workspace boot | Not set | Lost |
| Cookies | Kept, except on a switch to auth | Cleared | Lost |
| Credential cache | Kept | Kept | Re-read from the keyring |
| Keyring entries | Kept | Kept | Kept |

Closing the main window is not a quit: it only hides the window, and every piece of state above stays. See [Webview lifecycle and navigation](webview-lifecycle.md#close-and-hide).

## Related

- [Webview lifecycle and navigation](webview-lifecycle.md)
- [Account lifecycle](account-lifecycle.md)
- [IPC](../ipc/README.md)
- [Services](../services/README.md)
