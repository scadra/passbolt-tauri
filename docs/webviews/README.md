---
title: Webviews
sidebar_position: 1
---

# Webviews

This section documents the JavaScript side of Passbolt Desktop: the two webview apps in `apps/`, how they boot in each mode, the browser APIs they fake, and how their bundles reach the Rust binary.

Passbolt Desktop reuses the code of the Passbolt browser extension. The hidden **Background** webview runs the extension's controllers and OpenPGP.js as if it were the extension's background page; the visible **Rendered** webview mounts the React components of `passbolt-styleguide` as if it were one of the extension's pages. Neither knows it lives in Tauri, thanks to two adapters: a port (`IPCHandler`) that speaks topics over Tauri events, and a set of polyfills for the `chrome.*` APIs, `fetch` and the storage.

```mermaid
flowchart TB
  subgraph RV["apps/rendered-webview"]
    RE["index-MODE.js"] --> RA["AppImport / AppAuthentication / AppWorkspace"]
    RA --> SG["passbolt-styleguide components"]
    RA --> RP["IPCHandler + WebviewStorage"]
  end
  subgraph BG["apps/background-webview"]
    BE["index-MODE.js: polyfills"] --> BM["MainImport / MainAuth / MainWorkspace"]
    BM --> EV["desktop and extension event modules"]
    EV --> EXT["passbolt-browser-extension + openpgp"]
    BM --> BP["IPCHandler"]
  end
  RP <-->|"Tauri events, through Rust"| BP
```
