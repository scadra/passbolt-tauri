---
title: Models
sidebar_position: 12
---

# Models

This page lists every struct and enum in `src-tauri/src/models/`, with its fields, serde names and a JSON example.

| Module | Types | Direction |
|---|---|---|
| `ipc_message` | `IpcMessage`, `unwrap_ipc_array` | Both ways |
| `messaging` | `AllowedTopics` | Internal |
| `account_metadata` | `AccountMetadata`, `SecurityToken` | Keyring, Background |
| `account_secret` | `AccountSecret` | Keyring, Background |
| `mfa_request` | `MfaRequest` | From Background |
| `http_fetch_request` | `HttpFetchRequest` | From Background |
| `fetch_response` | `FetchResponse` | To Background and Rendered |
| `clipboard_request` | `ClipboardRequest` | From Background |
| `download_request` | `DownloadRequest` | From Background |
| `rbac_entry` | `RbacEntry`, `RbacAction` | To Rendered |

## IpcMessage

The single envelope of every IPC event, in `models/ipc_message.rs`. Derives `Serialize`, `Deserialize`, `Clone`, `Debug`.

| Field | Rust type | JSON name | Notes |
|---|---|---|---|
| `topic` | `String` | `topic` | Required. For a response, the request ID. |
| `status` | `Option<String>` | `status` | `SUCCESS` or `ERROR` on responses; omitted when `None`. |
| `message` | `Option<serde_json::Value>` | `message` | Any JSON payload; omitted when `None`. |
| `request_id` | `Option<String>` | `requestId` | Defaults to `None`; always serialised, as `null` when absent. |
| `with_multiple_param` | `bool` | `withMultipleParam` | Defaults to false. |

| Constructor | Result |
|---|---|
| `IpcMessage::new(topic, message)` | `status` and `request_id` are `None`. |
| `IpcMessage::success(request_id, message)` | `topic` and `requestId` are the request ID, `status` is `SUCCESS`. |
| `IpcMessage::error(request_id, message)` | Same, with `status` `ERROR`. |

```json title="A request"
{ "topic": "passbolt.rbacs.find-me", "requestId": "<UUID>", "message": [], "withMultipleParam": false }
```

```json title="Its response"
{ "topic": "<UUID>", "status": "SUCCESS", "requestId": "<UUID>", "message": [], "withMultipleParam": false }
```

### unwrap_ipc_array

```rust
pub fn unwrap_ipc_array(value: &serde_json::Value) -> &serde_json::Value
```

The JavaScript `IPCHandler.request()` wraps arguments in an array. This returns the first element of an array (or the array itself when empty), and any other value unchanged. Used by `save_account` and the clipboard, download, cookie, HTTP fetch and asset handlers.

## AllowedTopics

The topic whitelist, in `models/messaging.rs`.

| Field | Content |
|---|---|
| `topics: HashSet<String>` | The `values()` of the 33 `define_topics!` modules, plus 21 native topics from `config.rs`. |
| `reserved_topics: HashSet<String>` | 22 known topics Rendered may not send, such as `passbolt.background.save-account`, `passbolt.background.store-passphrase`, `passbolt.http.fetch`, `passbolt.auth.after-login`, `passbolt.auth.redirect-to-mfa` and the three `passbolt.background.localstorage-*` topics. |

| Method | Returns |
|---|---|
| `AllowedTopics::new()` / `default()` | Builds both sets. |
| `is_allowed(topic)` | `topic` is in `topics`. |
| `is_allowed_from_rendered(topic)` | `is_allowed` and not reserved. |

`RenderedTopicService` owns one instance. The full lists and their rationale are in [IPC](../ipc/README.md).
