---
title: Request and response
sidebar_position: 4
---

# Request and response

This page explains how a reply finds its request: the `requestId` and the webview it came from, the one-shot whitelist in Rust, and the requests Rust holds back to post-process.

## The rule: the reply topic is the request ID

A request carries a fresh UUID in `requestId`. The receiver answers with a message whose `topic` is that UUID and whose `status` is `SUCCESS` or `ERROR`. The sender has registered a one-time listener on that UUID (`IPCHandler.once(requestId, ...)`), which resolves or rejects the Promise.

Rust sits in the middle and decides whether a reply may pass, and where it goes. That state lives in `IpcState` (`src-tauri/src/state/ipc_state.rs`), field `ipc` of `AppState`.

## The collections of `IpcState`

| Field | Type | Holds | Filled by | Emptied by |
|---|---|---|---|---|
| `request_ids` | `RwLock<HashMap<String, RequestEntry>>` | Requests of Rendered, of the tray and of Rust waiting for an answer from Background. A `RequestEntry` holds `created_at` and `origin`. | `add_request_id(id, origin)` | `proceed_request_id`, `claim_response`, TTL cleanup |
| `background_request_ids` | `Mutex<HashMap<String, Instant>>` | Requests of Background waiting for an answer from the user in Rendered. | `add_background_request_id` | `proceed_background_request_id`, TTL cleanup |
| `pending_requests` | `RwLock<HashMap<String, String>>` | Request ID to original topic, for replies Rust must post-process. | `add_pending_request` | `claim_response`, `take_pending_request_by_topic`, `remove_pending_request`, TTL cleanup |
| `pending_messages` | `Mutex<Vec<IpcMessage>>` | Messages for Rendered held while it is not ready. | `push_pending_message` | `drain_pending_messages`, `clear_pending_messages` |
| `pending_messages_tray` | `Mutex<Vec<IpcMessage>>` | Storage updates for the tray held while it is not ready. | `push_pending_message_tray` | `drain_pending_messages_tray`, `clear_pending_messages_tray` |

`RwLock` and `Mutex` are the poison-free wrappers of `src-tauri/src/utils/sync.rs`. The two buffers are covered in [Buffering and the ready handshake](buffering-and-ready.md).

## Requests from Rendered and the tray to Background

```mermaid
sequenceDiagram
  participant RV as Rendered or tray
  participant R as Rust
  participant S as IpcState.request_ids
  participant BG as Background
  RV->>R: topic T, requestId X
  R->>R: is_allowed_from_rendered(T), is_valid_uuid(X)
  R->>S: add_request_id(X, origin), cleanup of expired IDs
  R->>BG: forward
  BG->>R: topic X, status SUCCESS
  R->>R: is_valid_uuid(X)
  R->>S: claim_response(X) removes X, returns the origin
  R->>RV: forward_to_origin
  BG->>R: topic X again
  R->>S: claim_response(X) finds nothing
  Note over R: dropped, warning logged
```

1. `RenderedTopicService::handle` validates the topic, then, when `requestId` is present, checks it with `is_valid_uuid` and calls `state.ipc.add_request_id(id, origin)`. The origin is `WebviewOrigin::Rendered` or `WebviewOrigin::Tray`, from the channel the message came on. An invalid `requestId` drops the whole message.
2. A message from Background whose topic is not one of the topics `BackgroundTopicService` matches falls into the catch-all arm. A topic that is not a UUID is dropped there.
3. `handle_response_forward` calls `state.ipc.claim_response(&ipc.topic)`. It returns `None` when nobody waits for this response: the ID is unknown, expired or already used. The message is dropped with `Response to an unknown request, dropping`.
4. Otherwise `forward_to_origin` sends the message to the webview that made the request: `forward_to_rendered` for `Rendered`, `forward_to_tray` for `Tray`.

### `claim_response` and `ClaimedResponse`

`claim_response` is the one-shot point. It consumes the request ID with `proceed_request_id`, then takes the matching `pending_requests` entry, if any:

```rust title="src-tauri/src/state/ipc_state.rs"
pub fn claim_response(&self, request_id: &str) -> Option<ClaimedResponse> {
    let origin = self.proceed_request_id(request_id)?;
    let original_topic = self.pending_requests.write().remove(request_id);
    Some(ClaimedResponse { origin, original_topic })
}
```

| Field of `ClaimedResponse` | Meaning |
|---|---|
| `origin` | The `WebviewOrigin` that emitted the request: where the response goes back to. |
| `original_topic` | The topic of the request, when it was registered for post-processing (`passbolt.rbacs.find-me`). |

Rust registers one ID of its own the same way: `send_account_kit` calls `add_request_id` before it sends `passbolt.account.set-current` to Background. The reply of Background (`worker.port.emit(requestId, "SUCCESS")`) is then claimed and forwarded to Rendered like any other response.

### Format of a valid request ID

`is_valid_uuid` (`src-tauri/src/services/rendered_topic_service.rs`) uses this regular expression:

```text
^[0-9a-f]{8}-[0-9a-f]{4}-[0-5][0-9a-f]{3}-[089ab][0-9a-f]{3}-[0-9a-f]{12}$
```

Lowercase hexadecimal, version digit 0 to 5, variant digit `0`, `8`, `9`, `a` or `b`. The JS side generates IDs with `uuid` `v4()`, which matches.

### Expiry

`REQUEST_ID_TTL_SECONDS` is `1800` (30 minutes). There is no timer: `add_request_id` first calls `cleanup_expired_request_ids`, which drops the IDs older than the TTL. `add_background_request_id` does the same on its own map. The long TTL covers slow operations such as importing a large file or sharing a large folder.

## Requests from Background to the user

Two topics are requests of Background that the user answers in Rendered:

| Topic | Constant |
|---|---|
| `passbolt.passphrase.request` | `SecretTopics::PASSPHRASE_REQUEST` |
| `passbolt.folders.move-strategy.request` | `FolderTopics::MOVE_STRATEGY_REQUEST` |

```mermaid
sequenceDiagram
  participant BG as Background
  participant R as Rust
  participant S as IpcState.background_request_ids
  participant RV as Rendered
  BG->>R: topic passbolt.passphrase.request, requestId Y
  R->>S: add_background_request_id(Y)
  R->>RV: buffer_or_forward_to_rendered
  RV->>RV: the user types the passphrase
  RV->>R: topic Y, status SUCCESS, message passphrase
  R->>R: is_valid_uuid(Y)
  R->>S: proceed_background_request_id(Y) removes Y
  R->>BG: forward_to_background
```

- `handle_request_to_rendered` registers the ID only when it is a valid UUID; without one it logs `without a valid requestId, no answer expected` and still forwards the prompt.
- On the way back, `RenderedTopicService::handle` checks this case **first**, before the whitelist: a UUID topic that Background is waiting for goes straight to Background. Any other UUID topic from Rendered is not in the whitelist and is dropped.

## Requests Rust post-processes

`pending_requests` maps a request ID to the topic of the request. Rust uses it in two places.

### RBAC: `passbolt.rbacs.find-me`

1. Rendered sends `passbolt.rbacs.find-me` with a request ID. `handle_rbac_request` (`rendered_handlers.rs`) calls `add_pending_request(id, "passbolt.rbacs.find-me")`, then forwards.
2. Background answers with the RBAC list of the user.
3. `claim_response` returns `original_topic` `passbolt.rbacs.find-me`, so `handle_response_forward` calls `rbac_service::inject_desktop_denies(&mut ipc.message)` before forwarding.

`inject_desktop_denies` sets `control_function` to `Deny` for these UI actions, adding the entry when it is missing:

| UI action |
|---|
| `Administration.viewWorkspace` |
| `Duo.configuration` |
| `Avatar.upload` |
| `Mobile.transfer` |
| `Desktop.transfer` |
| `Profil.accountRecovery` |

### Account import: `passbolt.background.save-account`

The import of an account kit answers Rendered only after a full reload into the auth mode:

1. Rendered requests `passbolt.auth-import.import-account` with ID `R`.
2. Background (`ImportAccountController`) sends `passbolt.background.save-account` with the account kit and `requestId: R` inside the payload.
3. `account_service::save_account` writes the account to the keyring, calls `add_pending_request(R, "passbolt.background.save-account")`, then navigates both webviews to the auth mode.
4. When the new Background signals `passbolt.background.is-ready`, `handle_background_ready` calls `take_pending_request_by_topic("passbolt.background.save-account")` and sends `IpcMessage::success(R, None)` to Rendered.

If saving fails, `handle_save_account` sends `IpcMessage::error` to Rendered with the error text, using the `requestId` of the `save-account` message itself.

## Requests Rust answers itself

Some requests never reach the other webview. Rust replies with `IpcMessage::success(request_id, ...)` to the sender:

| Topic | Sender | Reply |
|---|---|---|
| `passbolt.http.fetch` | Background | `FetchResponse` as JSON, after an async `reqwest` call; `IpcMessage::error` with `Missing request data` or `Invalid request data` on a bad payload. |
| `passbolt.background.get-cookie` | Background | The cookie value, or `null`. |
| `passbolt.rendered.asset-fetch` | Rendered | `FetchResponse` with the embedded asset, base64 or utf8. |

These replies go through `forward_to_background` or `forward_to_rendered` directly. The IDs of Background requests are not registered in `request_ids`: Rust answers them itself.

A request with an ID that Rust registers but never answers stays in `request_ids` until the TTL removes it. `passbolt.rendered.is-ready` sent with `port.request` (in `AppImport.js` and `RenderedWebview.js`) is one: Rust handles the topic and sends no reply.

## On the JS side

`IPCHandler.request` keeps at most one request in flight per webview (`_maxConcurrentRequests = 1`) and releases the slot after the reply or after 1 second (`setTimeout(..., 1000)`), whichever comes first. The Promise itself has no timeout. See [JS IPC API](js-ipc-api.md).

## Related

- [Rendered to Background](rendered-to-background.md)
- [Background to Rendered](background-to-rendered.md)
- [Wire envelope](wire-envelope.md)
- [Security](../security/README.md)
