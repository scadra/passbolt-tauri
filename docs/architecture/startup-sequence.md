---
title: Startup sequence
sidebar_position: 4
---

# Startup sequence

This page follows the application from `main()` to the moment both webviews are ready and know about each other.

## 1. Build the Tauri application

`main()` in `src-tauri/src/main.rs` runs these steps, in order:

| Step | Code | Effect |
|---|---|---|
| Logger | `env_logger::init()` | Reads `RUST_LOG`. See [Error handling and logging](error-handling-and-logging.md). |
| Context | `tauri::generate_context!()` | Loads `tauri.conf.json`, the capabilities and the isolation application. |
| Isolation schema | `context.pattern()` | If the pattern is `tauri::Pattern::Isolation`, keeps its `schema` (for example `isolation-870dae28-...`), needed later for the CSP `frame-src`. |
| Protocol service | `ProtocolService::new(isolation_schema.clone())` | Created before the builder and moved into the protocol closure. |
| Plugin | `.plugin(tauri_plugin_opener::init())` | Opens the allowed external links in the system browser. |
| State | `.manage(AppState::default())` | Creates the state, including two random UUIDs (one per webview) and the shared `reqwest::Client`. |
| Command | `.invoke_handler(generate_handler![debug_ping])` | A test command returning `"pong"`. The isolation hook does not allow it, so the webviews cannot call it. |
| Protocol | `.register_asynchronous_uri_scheme_protocol("passbolt", ...)` | Each request is answered by `protocol_service.handle_request(&url, &state)`. |
| Setup | `.setup(...)` | See the next step. |
| Run | `.run(context)` | Enters the event loop; an error aborts with `error while running tauri application`. |
