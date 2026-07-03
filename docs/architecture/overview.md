---
title: Overview
sidebar_position: 2
---

# Overview

This page explains how Passbolt Desktop is built: one Rust process, two isolated webviews, and a topic-based message bus between them.

## The dual-webview model

Passbolt Desktop reuses the code of the Passbolt browser extension. In a browser, the extension has a visible part (the pages and the popup, built with `passbolt-styleguide`) and a hidden part (the background page, which holds the private key and calls the API). The desktop application keeps the same split and turns each part into a webview:

| Webview | Label | Visible | Runs | Can reach |
|---|---|---|---|---|
| Rendered | `rendered-webview` | Yes, a 1024 x 768 window titled `Passbolt` | React UI from `passbolt-styleguide` (`apps/rendered-webview`) | Its own `passbolt://` origin, the Tauri IPC, images of the trusted domain |
| Background | `background-webview` | Never, `skip_taskbar(true)` | `passbolt-browser-extension` and OpenPGP.js behind WebExtension polyfills (`apps/background-webview`) | Its own `passbolt://` origin and the Tauri IPC only |

Neither webview talks to the other: every message goes through Rust. Neither may `fetch` the Passbolt server either: every API request of the Background webview is proxied by Rust (`passbolt.http.fetch`, see `src-tauri/src/services/http_fetch_service.rs`). Rendered only loads images of the trusted domain, and shows the server's own MFA page during an MFA sign-in.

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

  ISO["Isolation iframe: src/isolation/index.js"]

  subgraph RUST["Rust core - src-tauri"]
    LIS["ipc_listener_service: one listener per webview"]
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
  AUTH --> KR
  KR --> OS
  HTTP --> SRV
  PROTO --> LFS
  PROTO -. "HTML, JS, CSS, fonts, images" .-> RV
  PROTO -. "HTML, JS" .-> BV
  NAV -. "creates, guards, navigates" .-> RV
  NAV -. "creates, guards, navigates" .-> BV
  RTS --- STATE
  BTS --- STATE
  PROTO --- STATE
```
