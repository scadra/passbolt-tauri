---
title: Introduction
sidebar_position: 1
slug: /
---

# Passbolt Desktop

Run [Passbolt](https://www.passbolt.com), the open source password manager for teams, as a native
desktop application on macOS, Windows and Linux.

Passbolt Desktop is a [Tauri v2](https://v2.tauri.app) application. A Rust core hosts two isolated
webviews: a visible one that draws the Passbolt interface, and a hidden one that holds the private
key, runs OpenPGP and drives every call to the Passbolt server, which Rust performs on its
behalf. The two never talk directly: every message goes through Rust, which checks it against a
whitelist of topics before forwarding it.

```mermaid
flowchart LR
  subgraph Rendered["Rendered webview (visible)"]
    UI["React UI from passbolt-styleguide"]
  end
  subgraph Rust["Rust core (Tauri)"]
    RT["RenderedTopicService: validates"]
    BT["BackgroundTopic: routes, handles native topics"]
    PS["ProtocolService: passbolt:// assets"]
    HF["HTTP fetch proxy: reqwest + cookie jar"]
    KS["OS keyring"]
  end
  subgraph Background["Background webview (hidden)"]
    EXT["passbolt-browser-extension + OpenPGP.js"]
  end
  Server[("Passbolt server")]
  UI -- "rendered-ipc-message" --> RT
  RT -- "background-ipc-forward" --> EXT
  EXT -- "background-ipc-message" --> BT
  BT -- "rendered-ipc-forward" --> UI
  BT -- "passbolt.http.fetch" --> HF
  HF -- "HTTPS" --> Server
  BT --- KS
  PS -. "serves both webviews" .- UI
  PS -. "serves both webviews" .- EXT
```

## What is in the box

| Part | What it does | Where |
|---|---|---|
| Rust core | Creates the webviews, serves their assets on `passbolt://`, routes IPC, stores the account in the OS keyring, performs the HTTP requests and keeps the cookies. | `src-tauri/` |
| Background webview | Runs the code of the Passbolt browser extension (controllers, services, OpenPGP) behind polyfills of the WebExtensions APIs. Every API call and every decryption happens here. | `apps/background-webview/` |
| Rendered webview | Draws the Passbolt interface with the React components of `passbolt-styleguide`. It cannot reach the network and never sees the private key. | `apps/rendered-webview/` |
| Isolation iframe | The Tauri isolation pattern: filters what the webviews may call on the Tauri bridge. | `src/isolation/` |
