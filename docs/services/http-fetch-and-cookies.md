---
title: HTTP fetch and cookies
sidebar_position: 6
---

# HTTP fetch and cookies

This page documents how Rust performs every HTTP request of the Background webview (`http_fetch_service`) and keeps the session cookies (`CookieState`, `cookie_service`).

Neither webview talks to the network. The Background CSP has no HTTPS origin in `connect-src`; its fetch polyfill sends each request over IPC on `passbolt.http.fetch`, and Rust makes it with `reqwest`.

## Request path

```mermaid
sequenceDiagram
    participant BG as Background fetch polyfill
    participant H as handle_http_fetch
    participant F as handle_fetch
    participant C as CookieState
    participant S as Passbolt server
    BG->>H: passbolt.http.fetch, requestId, HttpFetchRequest
    H->>F: spawn async task
    F->>F: classify_origin
    F->>C: to_cookie_header, Trusted only
    F->>S: reqwest request
    S-->>F: status, headers, body
    F->>C: harvest Set-Cookie, Trusted only
    F-->>H: FetchResponse
    H->>BG: IpcMessage::success on requestId
```

`handle_http_fetch` in `src-tauri/src/services/topics/background_handlers.rs`:

- ignores a message without `requestId`;
- answers `IpcMessage::error(requestId, "Missing request data")` when `message` is absent, and `"Invalid request data"` when it does not parse as `HttpFetchRequest` (after `unwrap_ipc_array`);
- clones the trusted domain, the `CookieState` and the shared `reqwest::Client` from `AppState`, then runs `handle_fetch` in `tauri::async_runtime::spawn`;
- always answers with `IpcMessage::success`, even for 403 or 502: the HTTP status is inside the `FetchResponse`.
