---
title: Error handling and logging
sidebar_position: 11
---

# Error handling and logging

This page explains how the Rust core reports errors, how they reach the webviews, and how to read the logs.

## The AppError type

`src-tauri/src/error.rs` defines one error enum with `thiserror`:

```rust title="src-tauri/src/error.rs"
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Unauthorized topic: {0}")]
    UnauthorizedTopic(String),
    #[error("Invalid request ID: {0}")]
    InvalidRequestId(String),
    #[error("Credential error: {0}")]
    CredentialError(String),
    #[error("Webview not found: {0}")]
    WebviewNotFound(String),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Tauri error: {0}")]
    TauriError(#[from] tauri::Error),
}
```

Only `keyring_service.rs` uses it today, with `CredentialError`, for every keyring read, write and delete failure, and for "No account to update". The other variants are declared but not built anywhere.

## How errors are handled

The Rust core does not stop on a bad message. Each layer handles its own failures:

| Where | Failure | Handling |
|---|---|---|
| `ipc_listener_service` | Payload is not an `IpcMessage` | `error!` log, message dropped |
| `RenderedTopicService` | Topic not whitelisted, or reserved for Rust and Background | `warn!` log, message dropped |
| `RenderedTopicService` | `requestId` is not a lowercase UUID | `warn!` log, message dropped |
| `BackgroundTopicService` | Unknown topic that is not a UUID | `warn!` log, message dropped |
| `handle_response_forward` | Response to an unknown, expired or answered request | `warn!` log, message dropped |
| `forward_to_background` | Background page not loaded | `warn!` log, message dropped |
| `handle_save_account` | Parse or keyring error | `ERROR` message to Rendered on the request ID |
| `handle_http_fetch` | Missing or invalid request | `ERROR` message to Background on the request ID |
| `settings_service` | Keyring write fails, or rotated key refused | `warn!` log; the cache is not updated |
| `webview_security::harden` | `with_webview` fails | `error!` log, the webview is used anyway |
| `create_webviews` | Window build fails | `error!` log `[Setup] Failed to create webviews` |
| `navigate_webview` | Window missing or navigation fails | `warn!` log |

### Errors sent to the webviews

A failure the caller must know about is sent as an `IpcMessage` built by `IpcMessage::error(request_id, message)`: its `topic` is the request ID and its `status` is `"ERROR"`. Success uses `IpcMessage::success()` with `"SUCCESS"`. The JS `IPCHandler` rejects or resolves the matching promise. The envelope is described in the [IPC section](../ipc/README.md).

### Panics

Some code still panics on an unexpected state:

- `Mutex::lock().unwrap()` in every sub-state, if a mutex is poisoned.
- `.parse().unwrap()` of the URLs built in `create_webviews` and `navigate_webview`.
- `Response::builder()...unwrap()` in `protocol_service.rs`.
- `.expect("error while running tauri application")` in `main()`.

The release profile sets `panic = "abort"`, so a panic ends the process at once, without unwinding.
