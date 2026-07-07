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
| `build.beforeBuildCommand` | `npm run build:all` | Installs and builds both webviews before a release build. |
| `build.frontendDist` | `../apps/rendered-webview/dist` | Tauri's own asset folder. The application serves its assets through `rust-embed` instead. |
| `app.security.pattern` | `isolation`, from `../src/isolation` | Every IPC call goes through the isolation hook. |
| `app.security.csp` | `null` | Tauri adds no CSP of its own; `local_folder_service` writes one per page. |
| `app.windows` | absent | No window is created from the configuration; `webview_service` creates both. |

## Capabilities

Tauri v2 grants permissions per window label. The two files in `src-tauri/capabilities/` match the labels of `config.rs`.

| Capability | Windows | Permissions |
|---|---|---|
| `rendered-webview` | `main`, `rendered-webview` | `opener:default`, `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `rendered-webview`, `opener:allow-open-url` for `https://help.passbolt.com/*`, `https://www.passbolt.com/*` and `https://en.wikipedia.org/wiki/Phishing` |
| `background-webview` | `background-webview` | `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `background-webview`. No opener. |

The `main` label is listed but the application creates no window with that label.
