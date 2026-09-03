---
title: Overview
sidebar_position: 2
---

# Overview

This page explains how Passbolt Desktop is built: one Rust process, a system tray, three isolated webviews, and a topic-based message bus between them.

## The webview model

Passbolt Desktop reuses the code of the Passbolt browser extension. In a browser, the extension has visible parts (the pages and the quick access popup, built with `passbolt-styleguide`) and a hidden part (the background page, which holds the private key and calls the API). The desktop application keeps the same split and turns each part into a webview:

| Webview | Label | Visible | Runs | Can reach |
|---|---|---|---|---|
| Rendered | `rendered-webview` | Yes, a 1024 x 768 window titled `Passbolt`; closing it hides it | React UI from `passbolt-styleguide` (`apps/rendered-webview`) | Its own `passbolt://` origin, the Tauri IPC, images of the trusted domain |
| Background | `background-webview` | Never, `skip_taskbar(true)` | `passbolt-browser-extension` and OpenPGP.js behind WebExtension polyfills (`apps/background-webview`) | Its own `passbolt://` origin and the Tauri IPC only |
| Tray popup | `tray-popup` | On a click on the tray icon: a 380 px borderless window, `always_on_top` | `ExtQuickAccess` from `passbolt-styleguide` (`apps/rendered-webview/index-tray.js`) | Its own `passbolt://` origin, the Tauri IPC, inline images |

The system tray icon keeps the process alive when the main window is hidden. Its menu has **Open Passbolt**, **Lock** and **Quit**; a left click opens the popup. See [Webview lifecycle and navigation](webview-lifecycle.md#the-system-tray).

No webview talks to another: every message goes through Rust. Neither may `fetch` the Passbolt server either: every API request of the Background webview is proxied by Rust (`passbolt.http.fetch`, see `src-tauri/src/services/http_fetch_service.rs`). Rendered only loads images of the trusted domain, and shows the server's own MFA page during an MFA sign-in. The tray popup is a second view, with the same rights as Rendered: Rust routes its messages with the same service and the same whitelist.

## The big picture

```mermaid
flowchart TB
  subgraph RV["Rendered webview - visible window"]
    UI["React UI: AppImport / AppAuthentication / AppWorkspace"]
    RIPC["IPCHandler.js"]
    UI --- RIPC
  end

  subgraph BV["Background webview - hidden window"]
    EXT["passbolt-browser-extension controllers + OpenPGP.js"]
    POLY["WebExtension polyfills: storage, runtime, alarms, cookies, fetch"]
    BIPC["IPCHandler.js"]
    EXT --- POLY
    POLY --- BIPC
  end

  subgraph TV["Tray popup webview - shown from the tray"]
    QA["ExtQuickAccess"]
    TIPC["IPCHandler.js, tray channels"]
    QA --- TIPC
  end

  ISO["Isolation iframe: src/isolation/index.js"]

  subgraph RUST["Rust core - src-tauri"]
    LIS["ipc_listener_service: one app.listen per channel"]
    TRAY["tray_service: icon, menu, popup placement"]
    RTS["RenderedTopicService: whitelist + routing"]
    BTS["BackgroundTopicService: native topics + routing"]
    H["topics/handlers.rs: forward, buffer, navigate"]
    AUTH["auth_service / account_service / settings_service"]
    HTTP["http_fetch_service: reqwest proxy"]
    PROTO["ProtocolService: passbolt:// handler"]
    LFS["local_folder_service: index HTML + CSP"]
    NAV["navigation_service + webview_service"]
    STATE[("AppState")]
    KR["keyring_service"]
  end

  OS[("OS keyring")]
  SRV[("Passbolt server")]

  RIPC -- "rendered-ipc-message" --> ISO
  TIPC -- "tray-ipc-message" --> ISO
  BIPC -- "background-ipc-message" --> ISO
  ISO --> LIS
  LIS --> RTS
  LIS --> BTS
  RTS --> H
  BTS --> H
  BTS --> AUTH
  BTS --> HTTP
  H -- "rendered-ipc-forward" --> RIPC
  H -- "background-ipc-forward" --> BIPC
  H -- "tray-ipc-forward" --> TIPC
  TRAY -. "show, hide, place" .-> TV
  AUTH --> KR
  KR --> OS
  HTTP --> SRV
  PROTO --> LFS
  PROTO -. "HTML, JS, CSS, fonts, images" .-> RV
  PROTO -. "HTML, JS" .-> BV
  NAV -. "creates, guards, navigates" .-> RV
  NAV -. "creates, guards, navigates" .-> BV
  PROTO -. "HTML, JS, CSS" .-> TV
  RTS --- STATE
  BTS --- STATE
  PROTO --- STATE
```

## Components and responsibilities

### Rust core

| Component | File | Responsibility |
|---|---|---|
| Bootstrap | `src-tauri/src/main.rs` | Reads the isolation schema, registers the `passbolt://` protocol, starts the tray, registers the IPC listeners, picks the first mode, spawns the webview creation. |
| Configuration | `src-tauri/src/config.rs` | Protocol scheme, domain suffix, the three webview labels, the six IPC event names, native topic constants, platform URL helpers. |
| System tray | `src-tauri/src/services/tray_service.rs` | Tray icon and menu (Open, Lock, Quit), shows and places the popup on a left click. |
| Webview factory | `src-tauri/src/services/webview_service.rs` | Builds the three `WebviewWindow`s, wires navigation guards, page-load tracking, hardening, and the window events (hide on close, hide the popup on blur). |
| Navigation | `src-tauri/src/services/navigation_service.rs` | Navigation guards, mode switches of Rendered and Background, external links. |
| IPC entry | `src-tauri/src/services/ipc_listener_service.rs` | One `app.listen()` per channel, registered once at setup: `rendered-ipc-message`, `tray-ipc-message`, `background-ipc-message`. The event names, not an authenticated sender, tell Rust where a message comes from: see the security section. |
| Rendered and tray router | `src-tauri/src/services/rendered_topic_service.rs`, `services/topics/rendered_handlers.rs`, `services/topics/tray_handlers.rs` | Checks the topic against `AllowedTopics`, registers request IDs with their origin (`WebviewOrigin::Rendered` or `Tray`), handles the tray topics, forwards the rest to Background. |
| Background router | `src-tauri/src/services/background_topic_service.rs` | Handles the native topics of Background (ready signals, login, import, settings, HTTP, cookies, clipboard, downloads) and forwards events to Rendered, storage events to the popup too, and each response to the webview that asked. |
| Domain services | `auth_service.rs`, `account_service.rs`, `settings_service.rs`, `mfa_service.rs`, `rbac_service.rs`, `cookie_service.rs`, `clipboard_service.rs`, `download_service.rs`, `asset_service.rs`, `http_fetch_service.rs` | Login, import, logout, MFA, settings writes, RBAC, cookies, clipboard, downloads, assets, HTTP proxy. |
| Content | `protocol_service.rs`, `local_folder_service.rs` | Serves the embedded bundles and generates each `index-*.html` with its CSP. |
| Credentials | `keyring_service.rs` | Reads and writes `account-metadata` and `account-secret` in the OS keyring. |
| State | `src-tauri/src/state/` | `AppState` and its five sub-states, shared by every handler, behind the poison-free locks of `src-tauri/src/utils/sync.rs`. |
| Debug helpers | `src-tauri/src/services/debug_service.rs` | Debug-only stderr tracing (`trace_debug`, `trace_page_lock`), and helpers not called yet (`init_logger`, `is_debug`, `open_devtools`). |

### Webviews

| Part | Folder | Responsibility |
|---|---|---|
| Rendered entry points | `apps/rendered-webview/index-{import,auth,workspace}.js` | Mount `AppImport`, `AppAuthentication` or `AppWorkspace` with an `IPCHandler` port. |
| Tray entry point | `apps/rendered-webview/index-tray.js` | Waits for Background, then mounts `ExtQuickAccess` with an `IPCHandler` on the tray channels. |
| Background entry points | `apps/background-webview/index-{import,auth,workspace}.js` | Load the polyfills, then start `MainImport`, `MainAuth` or `MainWorkspace`. |
| IPC client | `apps/*/src/shared/IPCHandler.js` | `emit`, `on`, `once`, `request` over Tauri events. |
| Logger | `apps/*/src/shared/Logger.js` | `debug`, `info`, `warn`, `error`, silent when `NODE_ENV` is `production`. See [Error handling and logging](error-handling-and-logging.md#javascript). |
| Isolation hook | `src/isolation/index.js` | Filters every IPC call before it leaves a webview. See [Isolation](isolation.md). |

## Design principles

- **Separation of secrets.** The private key, the passphrase and the decrypted secrets live only in Background, which shows nothing to the user. Rendered and the popup display them only when Background sends them for display.
- **Rust is the router and the gatekeeper.** Rust checks who sent a message (one channel per webview), what it is (topic whitelist), and whether a response is expected and by whom (one-shot request IDs tagged with their origin).
- **Unique origins.** Each webview has its own random origin, `passbolt://UUID.passbolt.localhost`, so neither can load or navigate to the other's resources.
- **Everything embedded.** The JS bundles are compiled into the binary with `rust-embed`; nothing is loaded from disk or the network at run time.
- **Mode by page.** The application has three modes (import, auth, workspace), each with its own pair of bundles; changing mode means navigating Rendered and Background to new `index-*.html` pages. The popup keeps one page, `index-tray.html`.
- **Always running.** Closing the window hides it; the tray icon keeps the process, and the signed-in Background, alive until **Quit**.

:::note
The code on this branch is the one of passbolt-desktop, the team's working version, with security fixes added on top. Its architecture mirrors a former Windows (WinUI 3 / C#) implementation, and many Rust comments name their C# equivalent, such as `MainController.RenderedNavigationStarting`.
:::

The security model built on these principles is described in the [security section](../security/README.md).

## Related

- [Repository layout](repository-layout.md)
- [Startup sequence](startup-sequence.md)
- [Modes](modes.md)
- [Tray popup webview](../webviews/tray-webview.md)
- [IPC](../ipc/README.md)
- [Webviews](../webviews/README.md)
