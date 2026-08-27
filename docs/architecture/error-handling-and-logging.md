---
title: Error handling and logging
sidebar_position: 11
---

# Error handling and logging

This page explains how the Rust core reports errors, how they reach the webviews, and how to read the logs of Rust and of the three webviews.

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
    #[error("Tray init failed: {0}")]
    TrayInit(String),
}
```

Two services build it today:

- `keyring_service.rs`, with `CredentialError`, for every keyring read, write and delete failure, and for "No account to update".
- `tray_service.rs`, with `TrayInit` when the default window icon is missing or `TrayIconBuilder::build` fails; the `?` on the menu items goes through `TauriError`.

The other variants are declared but not built anywhere. `.claude/rules/thiserror-not-anyhow.md` asks for every new error to be a variant of `AppError`.

## How errors are handled

The Rust core does not stop on a bad message. Each layer handles its own failures:

| Where | Failure | Handling |
|---|---|---|
| `main.rs` `setup` | `tray_service::init()` fails | `error!` log `[Setup] Tray init failed`, the app runs without a tray |
| `ipc_listener_service` | Payload is not an `IpcMessage` | `error!` log with the payload, message dropped |
| `RenderedTopicService` | Topic not whitelisted, or reserved for Rust and Background (from Rendered or the tray popup) | `warn!` log, message dropped |
| `RenderedTopicService` | `requestId` is not a lowercase UUID | `warn!` log, message dropped |
| `BackgroundTopicService` | Unknown topic that is not a UUID | `warn!` log, message dropped |
| `handle_response_forward` | Response to an unknown, expired or answered request | `warn!` log, message dropped |
| `handle_request_to_rendered` | Prompt of Background without a valid `requestId` | `warn!` log, forwarded anyway, no answer expected |
| `forward_to_background` | Background page not loaded | `warn!` log, message dropped |
| `handle_save_account` | Parse or keyring error | `ERROR` message to Rendered on the request ID |
| `handle_http_fetch` | Missing or invalid request | `ERROR` message to Background on the request ID |
| `settings_service` | Keyring write fails, or rotated key refused | `warn!` log; the cache is not updated |
| `webview_security::harden` | `with_webview` fails, or (Windows) `CoreWebView2` or its settings are not reachable | `error!` or `warn!` log, the webview is used anyway |
| `create_webviews`, `create_tray_popup` | Window build fails | `error!` log `[Setup] Failed to create webviews` or `[Setup] Failed to create tray popup` |
| `tray_service`, `tray_handlers` | Popup or main window missing, `show`, `hide`, `set_size` or `set_position` fails | `warn!` or `debug!` log |
| `navigate_webview` | Window missing or navigation fails | `warn!` log |

### Errors sent to the webviews

A failure the caller must know about is sent as an `IpcMessage` built by `IpcMessage::error(request_id, message)`: its `topic` is the request ID and its `status` is `"ERROR"`. Success uses `IpcMessage::success()` with `"SUCCESS"`. The JS `IPCHandler` rejects or resolves the matching promise. A response reaches the webview that asked, Rendered or the tray popup, through `forward_to_origin`. The envelope is described in the [IPC section](../ipc/README.md).

### Panics

The state no longer panics on a poisoned lock: every sub-state but one uses the wrappers of `src-tauri/src/utils/sync.rs`, which recover the data. `.claude/rules/no-unwrap-in-services.md` forbids `unwrap` and `expect` in `services/` and `state/`, but some remain:

- `.lock().unwrap()` in `AuthState`, which uses `std::sync::Mutex`.
- `.parse().unwrap()` of the URLs in `handlers::navigate_webview` and `utils::url::to_webview_url`.
- `Regex::new(...).unwrap()` in `rendered_topic_service::is_valid_uuid`.
- `Response::builder()...unwrap()` in `protocol_service.rs`.
- `.expect("error while running tauri application")` in `main()`.

The release profile sets `panic = "abort"`, so a panic ends the process at once, without unwinding.

## Logging

### Rust

`main()` calls `env_logger::init()` in every build, so the `RUST_LOG` environment variable sets the level. The root `package.json` provides:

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
| `[PAGE]` | `on_page_load` of Rendered and Background, in `webview_service.rs` |
| `[NAV]` | `handlers::navigate_webview` |
| `[IPC]`, `[IPC tray]` | listeners, buffering, request ID clean-up; the tray listener logs payload sizes only |
| `[RenderedTopic]`, `[BackgroundTopic]`, `[TrayTopic]`, `[BgResponse]` | the routers and the response forwarding |
| `[forward_to_tray]` | each message emitted to the popup, at `debug` level: topic, status, request ID |
| `[TrayService]` | tray icon, menu events, popup placement |
| `[AuthService]`, `[AccountService]`, `[SettingsService]`, `[AssetService]`, `[ClipboardService]`, `[DownloadService]` | domain services |
| `[CookieService]` | cookie injection and extraction around MFA, with `DIAG` lines at `info` level that list cookie names, not values |
| `[NavigationService]` | navigation guards and external links |
| `[HTTP]` | HTTP proxy: method and URL of each request |
| `[Keyring]` | `keyring_service.rs` |
| `[Security]`, `[Security/LABEL]` | `webview_security.rs` |
| `[Webview]` | hardening failures, window events |
| `[CredentialCache]` | cache hits and misses, at `trace` level |

### The debug service

`src-tauri/src/services/debug_service.rs` gathers the debug-only behaviour. Each function checks `cfg!(debug_assertions)` and does nothing in a release build:

| Function | Used by | Effect |
|---|---|---|
| `trace_debug(message)` | `webview_service.rs`, for `[on_new_window]` | `eprintln!` of the message. |
| `trace_page_lock(label)` | `webview_service.rs`, around the page-loaded flag of Rendered | `eprintln!` of `[PL_LOCK] LABEL thread=...`. |
| `init_logger()` | nothing | Would call `env_logger::init()` in debug builds only; `main()` calls `env_logger::init()` directly. |
| `is_debug()` | nothing | `cfg!(debug_assertions)`. |
| `open_devtools(window)` | nothing | `webview_service` calls `window.open_devtools()` itself, under `#[cfg(debug_assertions)]`. |

### Debug diagnostics

Debug builds also print timing diagnostics to stderr with `eprintln!`, outside `RUST_LOG`:

| Prefix | Source |
|---|---|
| `[PROTO]`, `[LOCK]` | Each `passbolt://` request, with a sequence number, thread and time |
| `[EMIT]`, `[H_LOCK]` | Each `emit_to` (Rendered, Background, tray popup) and each check of the page-loaded flags, from the `diag_log!` macro of `handlers.rs` |
| `[PL_LOCK]` | Page-loaded flag changes of Rendered, from `trace_page_lock` |
| `[on_new_window]`, `[NavigationService]` | New window requests |
| `[HTTP] Cookie harvested` | Names of cookies stored from responses |
| `[DEBUG_PING]` | The `debug_ping` command |

`diag_log!` compiles to nothing in release builds. Three `[MFA_PERF]` lines in `auth_service.rs` and `background_handlers.rs` are printed in every build.

### JavaScript

Each webview logs to its own devtools console, available in debug builds.

Both webview apps have a `Logger` in `src/shared/Logger.js`, with `debug`, `info`, `warn` and `error`. Each method prints through the matching `console` method with a `[Background]` or `[Rendered]` prefix, and does nothing when `process.env.NODE_ENV` is `production`. `.claude/rules/use-logger-not-console.md` asks for it instead of `console.*`, with an area tag first: `Logger.debug("[IPCHandler]", message)`.

| Where | What logs today |
|---|---|
| Background `IPCHandler` | `Logger.warn` for an invalid `emit()`, the only `Logger` call of both apps. Every received message with `console.log`. |
| Rendered and tray `IPCHandler` | Every emitted and received message with `console.log`, labelled `[IPC rendered]` or `[IPC tray]`. |
| Other code | `console.*` directly, for example `AppAuthentication` (the settings it loads), `MainWorkspace` (the clipboard override) and `index-tray.js` (`[QA]` lines). |

The `IPCHandler` of each webview logs each message by its topic and the shape of its content only (`string(12)`, `object(3 keys)`, ...), never the content itself, because it may hold a passphrase, a key or a secret. The isolation hook logs each blocked call as `Isolation: Blocked ...`.

:::caution
Both `webpack.config.js` set `mode: 'development'`, so webpack defines `NODE_ENV` as `development` in every bundle, the release ones included: `Logger` never goes silent, and the `console.*` calls print anyway. When a payload fails to parse, `ipc_listener_service` logs the raw payload with it. Keep this in mind when you share logs.
:::

## Related

- [Application state](application-state.md)
- [Webview lifecycle and navigation](webview-lifecycle.md)
- [IPC](../ipc/README.md)
- [Contributing](../contributing/README.md)
