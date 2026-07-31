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

## NavigationState

| Field | Default | Set by |
|---|---|---|
| `background_ready` | false | `handle_background_ready` |
| `rendered_ready` | false | `handle_rendered_ready` |
| `background_page_loaded` | false | `on_page_load` of Background |
| `rendered_page_loaded` | false | `on_page_load` of Rendered |
| `current_mode` | `Import` | `main.rs`, `auth_service`, `account_service`, `navigation_service` |
| `trusted_domain` | `None` | `main.rs` and `save_account` (from `metadata.domain`); cleared by `rollback_import` |
| `isolation_schema` | `None` | `main.rs`, from `context.pattern()` |
| `background_uuid` | a UUID v4 | at construction, never changed |
| `rendered_uuid` | a UUID v4 | at construction, never changed |
| `mfa_active` | false | `require_mfa` (true), `handle_mfa_completed_from_page_load` and `reset_ready_flags` (false) |
| `import_pending` | false | `save_account` (true), `mark_signed_in` and `rollback_import` (false) |

Each field has a getter and a setter (`is_*`/`set_*`, `get_*`/`set_*`). `reset_ready_flags()` sets both ready flags, both page-loaded flags and `mfa_active` to false.

The `*_ready` flags mean the JavaScript app has mounted its listeners. The `*_page_loaded` flags mean the native webview finished loading the page, which makes `emit_to` safe on macOS.

## AuthState

| Method | Description |
|---|---|
| `set_passphrase(passphrase: String)` | Stores it as `Zeroizing<String>`. |
| `take_passphrase() -> Option<Zeroizing<String>>` | One-shot: the value is moved out and wiped when the caller drops it. |

The passphrase is written by `after_login` and `require_mfa` and read by `deliver_cached_passphrase`. It is never persisted.

## CookieState and CredentialCache

Documented with their services:

- `CookieState` in [HTTP fetch and cookies](http-fetch-and-cookies.md).
- `CredentialCache` in [Keyring and credentials](keyring-and-credentials.md).

## Who writes what

| Service | `ipc` | `navigation` | `auth` | `cookies` | `credentials` |
|---|---|---|---|---|---|
| `auth_service` | `add_request_id` | mode, `mfa_active`, `import_pending`, reset | set, take | read (inject) | read, fill from keyring |
| `account_service` | `add_pending_request` | domain, mode, `import_pending`, reset | none | none | set |
| `navigation_service` | clear (reset) | mode, `mfa_active`, reset | none | write (extract) | none |
| `http_fetch_service` | none | read domain | none | read, write | none |
| `cookie_service` | none | none | none | read, write | none |
| `background_handlers::handle_rotate_key` | none | none | none | none | `replace_private_key` |
| `protocol_service` | none | read UUIDs and domain | none | none | none |

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/state/app_state.rs` | 14 tests: one-shot request IDs, pending request lifecycle, ordered drain, passphrase take, modes, trusted domain, `reset_for_navigation`, `import_pending`, `claim_response` with and without topic, unknown request, one-shot Background requests, the two request directions kept apart. |
| `src-tauri/tests/state/credential_cache.rs` | 7 tests, see [Keyring and credentials](keyring-and-credentials.md). |

## Related

- [IPC](../ipc/README.md): how `IpcState` correlates requests and responses.
- [Authentication and account](auth-and-account.md): the mode transitions.
- [Models](models.md): `IpcMessage`, buffered in `pending_messages`.
