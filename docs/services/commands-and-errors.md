---
title: Commands, errors and config
sidebar_position: 13
---

# Commands, errors and config

This page lists the Tauri commands, the `AppError` type and the constants of `config.rs` that the services share.

## Tauri commands

The app registers one command, in `src-tauri/src/main.rs`:

```rust
#[tauri::command]
fn debug_ping() -> String {
    #[cfg(debug_assertions)]
    eprintln!("[DEBUG_PING] pong");
    "pong".into()
}
```

It is registered with `.invoke_handler(tauri::generate_handler![debug_ping])` and returns `"pong"`. No webview code calls it.

Every other exchange uses Tauri events, not commands. The isolation hook in `src/isolation/index.js` lets through only `plugin:event|emit`, `plugin:event|listen`, `plugin:event|unlisten` and `plugin:opener|open_url`, and the CSP `connect-src` lists only the three event IPC URLs, so `debug_ping` cannot be reached from the webviews.

### Capabilities

| File | Windows | Permissions |
|---|---|---|
| `src-tauri/capabilities/rendered-webview.json` | `main`, `rendered-webview` | `core:default`, `core:event:allow-listen` and `allow-emit` for `rendered-webview`, `opener:default`, `opener:allow-open-url` for `https://help.passbolt.com/*`, `https://www.passbolt.com/*`, `https://en.wikipedia.org/wiki/Phishing` |
| `src-tauri/capabilities/background-webview.json` | `background-webview` | `core:default`, `core:event:allow-listen` and `allow-emit` for `background-webview`. No opener. |

### Plugins

`tauri_plugin_opener` is the only plugin, used by `navigation_service::handle_new_window_requested`. `src-tauri/src/plugins/mod.rs` is an empty placeholder.
