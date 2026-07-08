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

The handlers that use it: `handle_clipboard`, `handle_download_file`, `handle_get_cookie`, `handle_http_fetch` (`background_handlers.rs`), `handle_asset_fetch` (`rendered_handlers.rs`) and `save_account` (`account_service.rs`).
