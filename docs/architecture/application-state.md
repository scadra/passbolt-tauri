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

## IpcState

`src-tauri/src/state/ipc_state.rs`.

| Field | Type | Role |
|---|---|---|
| `request_ids` | `Mutex<HashMap<String, Instant>>` | Request IDs of Rendered awaiting a response from Background. |
| `background_request_ids` | `Mutex<HashMap<String, Instant>>` | Request IDs of Background awaiting the user's answer in Rendered (passphrase prompt, move strategy). |
| `pending_requests` | `Mutex<HashMap<String, String>>` | Request ID to original topic, for responses Rust must post-process or resolve itself. |
| `pending_messages` | `Mutex<Vec<IpcMessage>>` | Messages for Rendered held until it is ready. |

| Method | Called by | Effect |
|---|---|---|
| `add_request_id` | `RenderedTopicService::handle` for each message with a valid `requestId`; `send_account_kit` | Inserts the ID with `Instant::now()`, after removing IDs older than `REQUEST_ID_TTL_SECONDS` (1800 seconds). |
| `proceed_request_id` | `claim_response` | Removes the ID, returns whether it was there. |
| `claim_response` | `handle_response_forward` | One-shot: consumes the ID and its `pending_requests` entry, returns `ClaimedResponse { original_topic }`, or `None` for an unknown, expired or answered ID. |
| `add_background_request_id` | `handle_request_to_rendered` | Same TTL clean-up, then insert. |
| `proceed_background_request_id` | `RenderedTopicService::handle` | Consumes the ID when Rendered answers. |
| `add_pending_request` | `handle_rbac_request` (`RbacTopics::FIND_ME`), `save_account` (`passbolt.background.save-account`) | Remembers the topic of a request. |
| `take_pending_request_by_topic` | `handle_background_ready` | Removes and returns the first request ID registered for a topic. |
| `push_pending_message`, `drain_pending_messages`, `clear_pending_messages` | `forward_to_rendered`, `buffer_or_forward_to_rendered`, `handle_rendered_ready`, `reset_for_navigation` | Buffer management. |

`has_pending_request`, `get_pending_request` and `remove_pending_request` also exist. How these collections make the request/response protocol work is explained in the [IPC section](../ipc/README.md).

## AuthState

`src-tauri/src/state/auth_state.rs` holds one field, `passphrase: Mutex<Option<Zeroizing<String>>>`.

| Method | Called by |
|---|---|
| `set_passphrase` | `auth_service::after_login`, `auth_service::require_mfa` |
| `take_passphrase` | `auth_service::deliver_cached_passphrase`, one-shot |

The passphrase lives here only between the login in auth mode and the boot of the workspace Background. It is never written to disk, and `Zeroizing` wipes it when dropped, including the copy `take_passphrase` returns.

## CookieState

`src-tauri/src/state/cookie_state.rs` holds `cookies: Arc<Mutex<HashMap<String, String>>>`, name to value. It lives in memory only.

| Method | Called by |
|---|---|
| `set_cookie` | `http_fetch_service` (from `Set-Cookie` of the trusted domain), `cookie_service::extract_cookies_from_webview` (after MFA) |
| `get_cookie` | `cookie_service::get_cookie`, for `passbolt.background.get-cookie` |
| `get_all_cookies` | `cookie_service::inject_cookies_into_webview`, before MFA |
| `to_cookie_header` | `http_fetch_service`, for requests to the trusted domain |
| `clear` | `auth_service::logout` |

## CredentialCache

`src-tauri/src/state/credential_cache.rs` holds `inner: Mutex<Inner>` with `metadata: Option<AccountMetadata>` and `secret: Option<AccountSecret>`. It avoids reading the keyring again, which on macOS can show a Keychain prompt.

| Method | Called by |
|---|---|
| `set_metadata`, `set_secret` | `determine_initial_mode`, `account_service::save_account`, `auth_service::send_account_kit` (after a keyring read) |
| `get_metadata`, `get_secret` | `auth_service::send_account_kit` |
| `with_secret` | Borrow the secret without cloning it. |
| `replace_private_key` | `handle_rotate_key`, after the keyring was updated |
| `clear` | Available; logout keeps the cache, because the auth screen needs the account. |

`AccountSecret` implements `ZeroizeOnDrop`: replacing or clearing the secret, or dropping a clone, wipes the private key from memory.

## What survives what

| Data | Mode switch | Logout | Quit |
|---|---|---|---|
| UUIDs | Kept | Kept | Lost: new ones next run |
| Mode | Changed | Set to `Auth` | Re-computed from the keyring |
| Trusted domain | Kept | Kept | Re-read from the keyring |
| Ready and page-loaded flags | Reset | Reset | Lost |
| `pending_messages` | Emptied | Emptied | Lost |
| Request IDs | Kept until answered or 30 minutes old | Same | Lost |
| Passphrase in `AuthState` | Taken by the workspace boot | Not set | Lost |
| Cookies | Kept | Cleared | Lost |
| Credential cache | Kept | Kept | Re-read from the keyring |
| Keyring entries | Kept | Kept | Kept |

## Related

- [Webview lifecycle and navigation](webview-lifecycle.md)
- [Account lifecycle](account-lifecycle.md)
- [IPC](../ipc/README.md)
- [Services](../services/README.md)
