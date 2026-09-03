---
title: Commands, errors and config
sidebar_position: 13
---

# Commands, errors and config

This page lists the Tauri commands, the `AppError` type, the debug helpers of `debug_service` and the constants of `config.rs` that the services share.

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
| `src-tauri/capabilities/tray-popup.json` | `tray-popup` | `core:default`, `core:event:allow-listen` and `allow-emit` for `tray-popup`, `opener:default`, `opener:allow-open-url` for `https://help.passbolt.com/*` and `https://www.passbolt.com/*` |

### Plugins

`tauri_plugin_opener` is the only plugin, used by `navigation_service::handle_new_window_requested` and `rendered_handlers::handle_open_getting_started`. `src-tauri/src/plugins/mod.rs` is an empty placeholder.

The `tauri` crate is compiled with the features `isolation`, `test`, `devtools`, `tray-icon`, `image-png` and `image-ico`.

## AppError

`src-tauri/src/error.rs`, built with `thiserror`.

| Variant | Message | Used by |
|---|---|---|
| `UnauthorizedTopic(String)` | `Unauthorized topic: ...` | Not constructed today. |
| `InvalidRequestId(String)` | `Invalid request ID: ...` | Not constructed today. |
| `CredentialError(String)` | `Credential error: ...` | `keyring_service`: every backend error and `No account to update`. |
| `WebviewNotFound(String)` | `Webview not found: ...` | Not constructed today. |
| `SerializationError(serde_json::Error)` | `Serialization error: ...` | `keyring_service`, through `?` on `serde_json::to_string`. |
| `TauriError(tauri::Error)` | `Tauri error: ...` | `tray_service::build_menu`, through `?` on the menu builders. |
| `TrayInit(String)` | `Tray init failed: ...` | `tray_service::init`: missing window icon, or the tray icon could not be built. |

Most services do not return `AppError`. They log and return early, or return a `String` error (`account_service::save_account`, `clipboard_service::write_to_clipboard`, `webview_security::harden`), or encode the failure in the answer (`FetchResponse` with status 400, 403 or 502). `key_validation` has its own `KeyCheckError`, see [Validation helpers](validation.md).

## debug_service

`src-tauri/src/services/debug_service.rs` gathers debug-only helpers. Each one does nothing in a release build.

| Function | Does | Called by |
|---|---|---|
| `trace_debug(message)` | `eprintln!` the message in debug builds | `webview_service`, on new window requests |
| `trace_page_lock(label)` | `eprintln!("[PL_LOCK] ...")` with the thread ID in debug builds | `webview_service::handle_rendered_page_load` |
| `init_logger()` | `env_logger::init()` in debug builds only | Nobody: `main.rs` calls `env_logger::init()` itself, in every build |
| `is_debug()` | `cfg!(debug_assertions)` | Nobody |
| `open_devtools(window)` | Opens the DevTools in debug builds | Nobody: `webview_service` calls `window.open_devtools()` under `#[cfg(debug_assertions)]` |

## config.rs

`src-tauri/src/config.rs` holds the shared constants and the platform URL helpers.

### Scheme, domain and labels

| Constant | Value |
|---|---|
| `PROTOCOL_SCHEME` | `passbolt` |
| `DOMAIN_SUFFIX` | `.passbolt.localhost` |
| `RENDERED_WEBVIEW_LABEL` | `rendered-webview` |
| `BACKGROUND_WEBVIEW_LABEL` | `background-webview` |
| `TRAY_WEBVIEW_LABEL` | `tray-popup` |

`DOMAIN_SUFFIX` ends in `.localhost` because WebView2 maps custom protocols to `http(s)://passbolt.HOST/`, and Chromium treats only `*.localhost` as a secure context, which `crypto.subtle` (used by the Tauri isolation bridge) requires.

### Event names

| Constant | Value | Direction |
|---|---|---|
| `RENDERED_IPC_MESSAGE` | `rendered-ipc-message` | Rendered to Rust |
| `RENDERED_IPC_FORWARD` | `rendered-ipc-forward` | Rust to Rendered |
| `BACKGROUND_IPC_MESSAGE` | `background-ipc-message` | Background to Rust |
| `BACKGROUND_IPC_FORWARD` | `background-ipc-forward` | Rust to Background |
| `TRAY_IPC_MESSAGE` | `tray-ipc-message` | Tray popup to Rust |
| `TRAY_IPC_FORWARD` | `tray-ipc-forward` | Rust to the tray popup |

### Native topics

| Constant | Topic |
|---|---|
| `BACKGROUND_READY` | `passbolt.background.is-ready` |
| `RENDERED_READY` | `passbolt.rendered.is-ready` |
| `BACKGROUND_LISTENER_READY` | `passbolt.background.listener-ready` |
| `BACKGROUND_STORE_PASSPHRASE` | `passbolt.background.store-passphrase` |
| `BACKGROUND_AUTHENTICATION_ERROR` | `passbolt.background.authentication-error` |
| `BACKGROUND_SET_THEME` | `passbolt.background.set-theme` |
| `BACKGROUND_SET_LOCALE` | `passbolt.background.set-locale` |
| `BACKGROUND_SET_SECURITY_TOKEN` | `passbolt.background.set-security-token` |
| `BACKGROUND_ROTATE_KEY` | `passbolt.background.rotate-private-key` |
| `BACKGROUND_DOWNLOAD_FILE` | `passbolt.background.download-file` |
| `BACKGROUND_GET_COOKIE` | `passbolt.background.get-cookie` |
| `BACKGROUND_CLIPBOARD` | `passbolt.clipboard.copy` |
| `ACCOUNT_SET_CURRENT` | `passbolt.account.set-current` |
| `SAVE_ACCOUNT` | `passbolt.background.save-account` |
| `BACKGROUND_HTTP_FETCH` | `passbolt.http.fetch` |
| `RENDERED_ASSET_FETCH` | `passbolt.rendered.asset-fetch` |
| `ERROR` | `passbolt.error` |
| `BACKGROUND_IMPORT` | `passbolt.background.import` |
| `BACKGROUND_AFTER_LOGOUT` | `passbolt.auth.after-logout` |
| `RENDERED_RELOAD` | `passbolt.tab.reload` |
| `BACKGROUND_CLIPBOARD_SET_TEXT` | `passbolt.background.clipboard-set-text` |

`passbolt.error` and `passbolt.background.import` are whitelisted but have no dedicated handler: from Background they are dropped as unknown non-UUID topics.

### Platform URL helpers

| Function | macOS and Linux | Windows |
|---|---|---|
| `browser_url(host, path)` | `passbolt://HOST/PATH` | `https://passbolt.HOST/PATH` |
| `browser_origin(uuid)` | `passbolt://UUID.passbolt.localhost/` | `https://passbolt.UUID.passbolt.localhost/` |
| `ipc_connect_src()` | `ipc://localhost/plugin:event\|listen` and `emit`, `unlisten` | `https://ipc.localhost/plugin:event\|listen` and `emit`, `unlisten` |
| `isolation_frame_src(schema)` | `SCHEMA://localhost` | `https://SCHEMA.localhost` |
| `to_navigation_url(url)` | unchanged | `passbolt://` replaced by `https://passbolt.` |

The Rust protocol handler always sees the `passbolt://` form: Tauri normalises the Windows URLs back. `utils::url::to_webview_url` turns a `passbolt://` URL into the `WebviewUrl` the builders take (`External` on Windows, `CustomProtocol` elsewhere).

## The define_topics! macro

`src-tauri/src/lib.rs` exports the macro that every `topics/*.rs` module uses:

```rust
define_topics!(ClipboardTopics {
    CLIPBOARD_COPY_TEMPORARILY_EVENT => "passbolt.clipboard.copy-temporarily",
    CLIPBOARD_COPY_EVENT => "passbolt.clipboard.copy",
    CLIPBOARD_CANCEL_FLUSH_EVENT => "passbolt.clipboard.cancel-content-flush",
});
```

It generates a unit struct with one `pub const NAME: &'static str` per line and a `values() -> Vec<&'static str>` that `AllowedTopics` collects.

## Related

- [Models](models.md): `AllowedTopics`, which uses these topics.
- [Navigation and webviews](navigation-and-webviews.md): where the URL helpers are used.
- [IPC](../ipc/README.md): the event names in use.
- [Security](../security/README.md): capabilities and isolation.
