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

## Logging

### Rust

`main()` calls `env_logger::init()`, so the `RUST_LOG` environment variable sets the level. The root `package.json` provides:

| Script | `RUST_LOG` |
|---|---|
| `npm run tauri:dev` | `warn,passbolt=info` |
| `npm run tauri:dev:debug` | `debug` |
| `npm run tauri:dev:trace` | `trace` |
| `npm run tauri:dev:release` | unset, release build |

Log lines start with a prefix naming their source:

| Prefix | Source |
|---|---|
| `[Setup]` | `main.rs` |
| `[PAGE]` | `on_page_load` of each webview, in `webview_service.rs` |
| `[NAV]` | `handlers::navigate_webview` |
| `[IPC]` | listeners, buffering, request ID clean-up |
| `[RenderedTopic]`, `[BackgroundTopic]` | the two routers |
| `[AuthService]`, `[AccountService]`, `[SettingsService]`, `[AssetService]` | domain services |
| `[NavigationService]` | navigation guards and external links |
| `[HTTP]` | HTTP proxy: method and URL of each request |
| `[Keyring]` | `keyring_service.rs` |
| `[Security]` | `webview_security.rs` |
| `[Webview]` | hardening failures |
| `[CredentialCache]` | cache hits and misses, at `trace` level |

### Debug diagnostics

Debug builds also print timing diagnostics to stderr with `eprintln!`, outside `RUST_LOG`:

| Prefix | Source |
|---|---|
| `[PROTO]`, `[LOCK]` | Each `passbolt://` request, with a sequence number, thread and time |
| `[EMIT]`, `[H_LOCK]` | Each `emit_to` and each check of the page-loaded flags, from the `diag_log!` macro of `handlers.rs` |
| `[PL_LOCK]` | Page-loaded flag changes of Rendered |
| `[on_new_window]`, `[NavigationService]` | New window requests |
| `[HTTP] Cookie harvested` | Names of cookies stored from responses |
| `[DEBUG_PING]` | The `debug_ping` command |

`diag_log!` compiles to nothing in release builds. Three `[MFA_PERF]` lines in `auth_service.rs` and `background_handlers.rs` are printed in every build.

### JavaScript

Each webview logs to its own devtools console, available in debug builds. The `IPCHandler` of each webview logs each message by its topic and the shape of its content only (`string(12)`, `object(3 keys)`, ...), never the content itself, because it may hold a passphrase, a key or a secret. The isolation hook logs each blocked call as `Isolation: Blocked ...`.

:::caution
When a payload fails to parse, `ipc_listener_service` logs the raw payload with it. Keep this in mind when you share logs.
:::

## Related

- [Application state](application-state.md)
- [Webview lifecycle and navigation](webview-lifecycle.md)
- [IPC](../ipc/README.md)
- [Contributing](../contributing/README.md)
