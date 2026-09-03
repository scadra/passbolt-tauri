---
title: Wire envelope
sidebar_position: 3
---

# Wire envelope

Every IPC message, in both directions, is one JSON object with the shape of `IpcMessage`; this page describes each field and shows real examples.

## The `IpcMessage` struct

`src-tauri/src/models/ipc_message.rs`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcMessage {
    pub topic: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<serde_json::Value>,

    #[serde(default, alias = "requestId", rename = "requestId")]
    pub request_id: Option<String>,

    #[serde(default, rename = "withMultipleParam")]
    pub with_multiple_param: bool,
}
```

## Fields

| JSON field | Rust field | Type | Required | Description |
|---|---|---|---|---|
| `topic` | `topic` | string | Yes | What the message is about. A topic name such as `passbolt.locale.get`, or, for a response, the `requestId` it answers. |
| `status` | `status` | `"SUCCESS"`, `"ERROR"` or absent | No | Present on responses only. Omitted when serializing if `None`. |
| `message` | `message` | any JSON | No | The payload. An array of arguments for a request made with `IPCHandler.request`, any value otherwise. Omitted when serializing if `None`. |
| `requestId` | `request_id` | string (UUID) or `null` | No | Set on a request that expects an answer. Rendered must send a lowercase UUID v1 to v5 (`is_valid_uuid`). Defaults to `None`. |
| `withMultipleParam` | `with_multiple_param` | boolean | No | Tells the JS receiver that `message` is a JSON string holding an array of arguments. Defaults to `false`. Rust never sets it, only passes it through. |

:::note
`requestId` is serialized even when it is `None` (as `null`): unlike `status` and `message`, it has no `skip_serializing_if`.
:::

Rust drops a payload that is empty or `null` without a log line (`parse_ipc_payload` returns `None`), and logs an error for a payload that is not a valid `IpcMessage`. The isolation hook already refuses both before they reach Rust.

The parse error line of each of the three listeners includes the raw payload. The tray listener otherwise logs only the size of a payload and its `topic`, `requestId` and `status`, because the tray sends passphrases and decrypted secrets.

## Constructors

| Function | Produces |
|---|---|
| `IpcMessage::new(topic, message)` | An event: `topic`, `message`, no status, no request ID. |
| `IpcMessage::success(request_id, message)` | A response: `topic` and `requestId` both set to `request_id`, `status` `"SUCCESS"`. |
| `IpcMessage::error(request_id, message)` | Same, with `status` `"ERROR"`. |

## The array convention and `unwrap_ipc_array`

`IPCHandler.request(topic, ...args)` always sends the arguments as an array in `message`, even for one argument. When Rust reads a request addressed to itself, it calls `unwrap_ipc_array`: a non-empty array gives its first element, anything else is returned unchanged.

```rust
pub fn unwrap_ipc_array(value: &serde_json::Value) -> &serde_json::Value {
    if let Some(array) = value.as_array() {
        array.first().unwrap_or(value)
    } else {
        value
    }
}
```

The functions that use it: `clipboard_service::write_from_ipc`, `download_service::download_from_ipc`, `cookie_service::handle_get_cookie_ipc`, `http_fetch_service::handle_fetch_from_ipc`, `account_service::save_account` (all in `src-tauri/src/services/`) and `handle_asset_fetch` (`rendered_handlers.rs`).

`handle_update_window_height` (`tray_handlers.rs`) does not use it: the tray sends the height with `port.emit`, so `message` is the number itself.

## Examples

### A request from Rendered

`port.request("passbolt.locale.get")` in `AppAuthentication.js`:

```json
{
  "topic": "passbolt.locale.get",
  "requestId": "7f1c2a9e-3b4d-4c5e-8f60-112233445566",
  "message": []
}
```

### A request with arguments

A request with one argument, for example `port.request("passbolt.secret.find-by-resource-id", resourceId)`:

```json
{
  "topic": "passbolt.secret.find-by-resource-id",
  "requestId": "0b6c5d4e-1a2b-4c3d-9e8f-aabbccddeeff",
  "message": ["8e3874ae-4b40-590b-968a-418f704b9d9a"]
}
```

### The response from Background

`worker.port.emit(requestId, "SUCCESS", result)` in Background builds:

```json
{
  "topic": "0b6c5d4e-1a2b-4c3d-9e8f-aabbccddeeff",
  "status": "SUCCESS",
  "message": { "...": "decrypted secret" }
}
```

### An error response

```json
{
  "topic": "0b6c5d4e-1a2b-4c3d-9e8f-aabbccddeeff",
  "status": "ERROR",
  "message": { "name": "PassboltApiFetchError", "message": "..." }
}
```

### An event with no answer

The storage polyfill of Background, after a write:

```json
{
  "topic": "passbolt.background.localstorage-update",
  "message": { "key": "resources", "value": "[...]" }
}
```

### An event from the tray

`ManageQuickAccessMode` of `passbolt-styleguide` reports the height of the popup with `port.emit("passbolt.quickaccess.update-window-height", height)`, on `tray-ipc-message`:

```json
{
  "topic": "passbolt.quickaccess.update-window-height",
  "status": null,
  "message": 612
}
```

Rust reads `message` as a number and resizes the `tray-popup` window. A `null` `status` deserializes to `None`.

### A message built by Rust

`send_account_kit` in `src-tauri/src/services/auth_service.rs` sends Background the account kit, after it registers the request ID with the origin `WebviewOrigin::Rendered`:

```json
{
  "topic": "passbolt.account.set-current",
  "message": {
    "accountMetaData": { "domain": "https://passbolt.example.com", "...": "..." },
    "accountSecret": { "...": "armored private key" }
  },
  "requestId": "c2a1d3e4-5f60-4a7b-8c9d-0e1f2a3b4c5d",
  "withMultipleParam": false
}
```

### A request from Background to Rust

The fetch polyfill of Background, `ipc.request('passbolt.http.fetch', {url, method, headers, body})`:

```json
{
  "topic": "passbolt.http.fetch",
  "requestId": "4d3c2b1a-0f9e-4d8c-a7b6-a5a4a3a2a1a0",
  "message": [
    {
      "url": "https://passbolt.example.com/auth/is-authenticated.json",
      "method": "GET",
      "headers": { "content-type": "application/json" },
      "body": null
    }
  ]
}
```

Rust deserializes the first element into `HttpFetchRequest` (`url`, `method` default `GET`, `headers` default empty, `body` optional) and answers with `IpcMessage::success(request_id, FetchResponse)`: `status`, `headers`, `body`, and `encoding` when it is set.

## How the JS receiver spreads the envelope

`IPCHandler._onMessage` in both apps (Rendered and the tray share the Rendered copy) dispatches on `topic`, or on `requestId` when `topic` is empty, and calls each listener with arguments derived from the envelope:

| Envelope | Listener is called with |
|---|---|
| `requestId` and `status` | `(status, message)` |
| `requestId`, `message` is an array | `(requestId, ...message)` |
| `requestId`, `withMultipleParam` true | `(requestId, ...JSON.parse(message))` |
| `requestId`, other `message` | `(requestId, message)` |
| `status`, no `requestId` | `(status, message)` |
| neither | `(...message)` if `message` is an array, else `(message)` |

That is why a Background listener reads `async (requestId, resourceId) => ...` and a response listener reads `(status, result)`.

## Related

- [Request and response](request-response.md)
- [JS IPC API](js-ipc-api.md)
- [Traffic overview](overview.md)
