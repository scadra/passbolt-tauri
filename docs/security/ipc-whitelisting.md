---
title: IPC whitelisting and response interception
sidebar_position: 6
---

# IPC whitelisting and response interception

See which messages Rust accepts from each webview, how request IDs are tracked so a response is delivered only once and only to someone who asked, and how Rust rewrites the RBAC response.

## The envelope

Every message is an `IpcMessage` (`src-tauri/src/models/ipc_message.rs`):

| Field | JSON | Role |
|---|---|---|
| `topic` | `topic` | What the message is. For a response, the request ID. |
| `status` | `status` | `SUCCESS` or `ERROR` on responses. |
| `message` | `message` | Any JSON payload. |
| `request_id` | `requestId` | UUID that the response will use as its topic. |
| `with_multiple_param` | `withMultipleParam` | Payload is a JSON-encoded argument list. |

`ipc_listener_service::parse_ipc_payload` ignores an empty or `null` payload and logs a parse error for anything that is not a valid envelope. The isolation hook has already refused any emit without a non-empty `topic` string.
