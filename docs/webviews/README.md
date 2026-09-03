---
title: Webviews
sidebar_position: 1
---

# Webviews

This section documents the JavaScript side of Passbolt Desktop: the two webview apps in `apps/`, the three webviews they run in, how they boot in each mode, the browser APIs they fake, and how their bundles reach the Rust binary.

Passbolt Desktop reuses the code of the Passbolt browser extension. The hidden **Background** webview runs the extension's controllers and OpenPGP.js as if it were the extension's background page; the visible **Rendered** webview mounts the React components of `passbolt-styleguide` as if it were one of the extension's pages; and the **tray popup**, built from the Rendered app, mounts the extension's quick access popup. None knows it lives in Tauri, thanks to two adapters: a port (`IPCHandler`) that speaks topics over Tauri events, and a set of polyfills for the `chrome.*` APIs, `fetch` and the storage.

```mermaid
flowchart TB
  subgraph RV["apps/rendered-webview"]
    RE["index-MODE.js"] --> RA["AppImport / AppAuthentication / AppWorkspace"]
    RA --> SG["passbolt-styleguide components"]
    RA --> RP["IPCHandler + WebviewStorage"]
    TE["index-tray.js"] --> QA["ExtQuickAccess"]
    QA --> TP["IPCHandler on tray channels + WebviewStorage"]
  end
  subgraph BG["apps/background-webview"]
    BE["index-MODE.js: polyfills"] --> BM["MainImport / MainAuth / MainWorkspace"]
    BM --> EV["desktop and extension event modules"]
    EV --> EXT["passbolt-browser-extension + openpgp"]
    BM --> BP["IPCHandler"]
  end
  RP <-->|"Tauri events, through Rust"| BP
  TP <-->|"Tauri events, through Rust"| BP
```

## Pages

| Page | What you learn |
|---|---|
| [What runs where](overview.md) | The two apps and three webviews side by side, the three modes and seven bundles, how a page is loaded, what the isolation hook allows. |
| [Background webview](background-webview.md) | Entry points, polyfill order, the boot of each mode, the sign in, the passphrase hand-over, the stubs for the tray popup, the desktop event modules and the topics Background emits. |
| [Background polyfills](background-polyfills.md) | `chrome.runtime`, `chrome.storage.local` and `session`, `chrome.alarms`, `chrome.commands`, `chrome.cookies`, `chrome.scripting`, `window.fetch` and the keyboard lock: behaviour and limits. |
| [Storage sync](storage-sync.md) | How Background's writes reach Rendered and the tray popup, the 50 ms batching, the flush before responses, and how `_passbolt_data` survives a mode change through `sessionStorage`. |
| [JavaScript IPC client](ipc-client.md) | `IPCHandler`: the channels of each webview, the message envelope, `on`, `once`, `emit`, `request`, the one-request-at-a-time queue, argument dispatch and log redaction. |
| [Browser extension reuse](extension-reuse.md) | Which extension event modules run as they are, which are rebuilt, which controllers are replaced and why. |
| [Rendered webview](rendered-webview.md) | The three React apps, their provider trees and routes, the login box, `RenderedWebview`, theme loading with `Stylesheet.js`, the `Logger`. |
| [Tray popup webview](tray-webview.md) | The quick access popup: window, entry point, boot, capability, CSP, what it sends and receives, the Background stubs it needs. |
| [Rendered polyfills](rendered-polyfills.md) | The desktop marker, locale fetch over IPC, external links through the opener plugin, drag and drop rebuilt from mouse events. |
| [Bundling and embedding](bundling.md) | The webpack configs, the `dist/` outputs (tray bundle included), `rust-embed`, how `ProtocolService` serves each path, the CSP each page gets, and the unused Vite template. |
| [Testing the webviews](testing.md) | Jest environments and setup files, what is covered, and the lint checks. |

## Key facts

- Each mode (import, auth, workspace) has its own pair of bundles. A mode change is a full page navigation of Rendered and Background; only `sessionStorage` survives it. The tray popup has one bundle, `rendered-tray.js`, for every mode.
- Background never calls the network itself: `window.fetch` for `https://` goes to Rust with `passbolt.http.fetch`, and Rust only talks to the account's domain and the pwned passwords API.
- Rendered and the popup never see the private key or the API: they read a one-way copy of Background's storage, pushed with `passbolt.background.localstorage-update`.
- Each webview sends at most one `request()` at a time; a slot is freed on the answer or after 1 second.
- The account itself lives in the OS keyring. Rust sends it to Background as an account kit (`passbolt.account.set-current`) every time Background starts listening, once the keyring holds an account.

## Related

- [IPC](../ipc/README.md): how Rust validates, routes and buffers the topics.
- [Architecture](../architecture/README.md): the whole system and its modes.
- [Security](../security/README.md): CSP, isolation and the threat model.
- [Rust services](../services/README.md): the Rust side of each native topic.
