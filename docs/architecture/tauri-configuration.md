---
title: Tauri configuration
sidebar_position: 9
---

# Tauri configuration

This page explains `tauri.conf.json`, the capabilities, the isolation pattern, the plugins and the Cargo setup of the crate.

## tauri.conf.json

```json title="src-tauri/tauri.conf.json"
{
  "productName": "passbolt-desktops",
  "version": "0.1.0",
  "identifier": "com.passbolt-desktops.app",
  "build": {
    "beforeDevCommand": "npm run dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "npm run build:all",
    "frontendDist": "../apps/rendered-webview/dist"
  },
  "app": {
    "security": {
      "pattern": {
        "use": "isolation",
        "options": { "dir": "../src/isolation" }
      },
      "csp": null
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.icns", "icons/icon.ico"]
  }
}
```

| Key | Value | Effect |
|---|---|---|
| `identifier` | `com.passbolt-desktops.app` | Bundle identifier. The keyring service name is a different string, `com.passbolt.desktop`, set in `KeyringService::default()`. |
| `build.beforeDevCommand`, `devUrl` | `npm run dev`, `http://localhost:1420` | Starts the root Vite server for `tauri dev`. The webviews do not use it: they load `passbolt://` URLs. |
| `build.beforeBuildCommand` | `npm run build:all` | Installs and builds both webview apps before a release build. |
| `build.frontendDist` | `../apps/rendered-webview/dist` | Tauri's own asset folder. The application serves its assets through `rust-embed` instead. |
| `app.security.pattern` | `isolation`, from `../src/isolation` | Every IPC call goes through the isolation hook. |
| `app.security.csp` | `null` | Tauri adds no CSP of its own; `local_folder_service` writes one per page. |
| `app.windows` | absent | No window is created from the configuration; `webview_service` creates all three. |
| `app.trayIcon` | absent | The tray icon is built in code by `tray_service::init()`, from the default window icon. |

## Capabilities

Tauri v2 grants permissions per window label. The three files in `src-tauri/capabilities/` match the labels of `config.rs`.

| Capability | Windows | Permissions |
|---|---|---|
| `rendered-webview` | `main`, `rendered-webview` | `opener:default`, `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `rendered-webview`, `opener:allow-open-url` for `https://help.passbolt.com/*`, `https://www.passbolt.com/*` and `https://en.wikipedia.org/wiki/Phishing` |
| `background-webview` | `background-webview` | `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `background-webview`. No opener. |
| `tray-popup` | `tray-popup` | `opener:default`, `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `tray-popup`, `opener:allow-open-url` for `https://help.passbolt.com/*` and `https://www.passbolt.com/*` |

The `main` label is listed but the application creates no window with that label.

## The isolation pattern

With the isolation pattern, Tauri loads `src/isolation/index.html` in a hidden iframe of each webview, on its own origin (`isolation-ID://localhost`, or `https://isolation-ID.localhost` on Windows). Every IPC call from the page is passed to `window.__TAURI_ISOLATION_HOOK__` in that iframe, and is sent to Rust only if the hook returns it.

`main.rs` reads the generated schema from `context.pattern()` and gives it to `ProtocolService`, which allows it in the CSP `frame-src` of every page. The page also hides the iframe with a `#__tauri_isolation__` style rule.

The hook in `src/isolation/index.js` runs three checks:

1. **Command whitelist.** Only `plugin:event|emit`, `plugin:event|listen`, `plugin:event|unlisten` and `plugin:opener|open_url` pass. Custom commands, such as `debug_ping`, are blocked.
2. **Event names.** `emit`, `listen` and `unlisten` must name one of `rendered-ipc-message`, `background-ipc-message`, `rendered-ipc-forward`, `background-ipc-forward`, `tray-ipc-message`, `tray-ipc-forward`.
3. **Envelope shape.** For `emit`, the payload must exist, parse as JSON if it is a string, be a plain object (not `null`, not an array), and have a non-empty `topic` string.

Anything else returns `null`, which drops the call, and logs `Isolation: Blocked ...` in the console. An exception in the hook also blocks the call.

The hook cannot know which webview sent the call. Rust tells the senders apart by their channel: one `app.listen()` per `*-ipc-message` event name. See [Webview lifecycle and navigation](webview-lifecycle.md) and the [security section](../security/README.md).

## Plugins

| Plugin | Registered in | Used for |
|---|---|---|
| `tauri-plugin-opener` 2.5 | `main.rs`, `.plugin(tauri_plugin_opener::init())` | `navigation_service::handle_new_window_requested` opens allowed links in the system browser; `rendered_handlers::handle_open_getting_started` opens `https://www.passbolt.com/start` for the tray popup; `externalLinkPolyfill.js` calls `plugin:opener\|open_url` from Rendered. |

`src-tauri/src/plugins/mod.rs` is an empty placeholder and is not declared in `lib.rs`. `tauri-plugin-devtools` is commented out in `Cargo.toml` because its tracing subscriber saturated the main thread.

## Cargo.toml

| Section | Content |
|---|---|
| `[package]` | `name = "passbolt"`, `edition = "2021"`, `rust-version = "1.80.0"` |
| `[build-dependencies]` | `tauri-build` 2.5.6 with the `isolation` feature; `build.rs` only calls `tauri_build::build()` |
| `[dependencies]` | `tauri` 2.10.3 with the features below; `tauri-plugin-opener` 2.5.3; `keyring` 3 (`apple-native`, `windows-native`, `sync-secret-service`, `crypto-rust`); `serde`, `serde_json`; `uuid` (v4); `thiserror` 2; `log`, `env_logger`; `rust-embed` 8 (`include-exclude`); `url`; `dirs`; `regex-lite`; `zeroize` (`derive`, `serde`); `cookie`; `reqwest` 0.12 (`json`); `base64`; `arboard` (no default features) |
| macOS only | `objc2`, `objc2-web-kit`, for WKWebView hardening |
| Windows only | `windows` 0.61 with `Security_Credentials`, for `PasswordVault`; `webview2-com` 0.38, for the WebView2 hardening of `webview_security.rs` |
| `[features]` | `default = ["custom-protocol"]`, `custom-protocol = ["tauri/custom-protocol"]` |
| `[profile.release]` | `panic = "abort"`, `codegen-units = 1`, `lto = true`, `opt-level = "s"`, `strip = true` |

### Tauri features

| Feature | Why |
|---|---|
| `isolation` | The isolation pattern of `tauri.conf.json`. |
| `test` | `tauri::test` mocks for the Rust tests. |
| `devtools` | Makes the DevTools API available in release builds too (debug builds have it without the feature). The builders still pass `devtools(cfg!(debug_assertions))` and open the DevTools under `#[cfg(debug_assertions)]`, so release builds keep them off. |
| `tray-icon` | `TrayIconBuilder`, the menu and the click events of `tray_service.rs`. |
| `image-png`, `image-ico` | PNG and ICO decoding for `tauri::image::Image`. The crate does not decode an icon itself: the tray takes `app.default_window_icon()`. |

### Credential backends

`KeyringService` stores two entries, `account-metadata` (JSON) and `account-secret`, under the service `com.passbolt.desktop`:

| Platform | Backend |
|---|---|
| macOS | Keychain, through the `keyring` crate |
| Linux | Secret Service, through the `keyring` crate |
| Windows | WinRT `PasswordVault`, called directly, because the Win32 `CredWrite` used by `keyring` limits a secret to 2560 bytes, too small for an armored PGP key |

To remove the account on macOS during development, run `npm run account:delete:macos`.

## Related

- [The passbolt:// protocol](protocol-and-content-serving.md)
- [Repository layout](repository-layout.md)
- [Security](../security/README.md)
- [Getting started](../getting-started/README.md)
