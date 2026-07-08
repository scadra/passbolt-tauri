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
