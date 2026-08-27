---
title: Introduction
sidebar_position: 1
slug: /
---

# Passbolt Desktop

Run [Passbolt](https://www.passbolt.com), the open source password manager for teams, as a native
desktop application on macOS, Windows and Linux.

Passbolt Desktop is a [Tauri v2](https://v2.tauri.app) application. A Rust core hosts three isolated
webviews: a visible one that draws the Passbolt interface, a hidden one that holds the private
key, runs OpenPGP and drives every call to the Passbolt server, which Rust performs on its
behalf, and a quick access popup that opens from the system tray icon. The webviews never talk
directly: every message goes through Rust, which checks it against a whitelist of topics before
forwarding it to the right webview.

The code is the one of **passbolt-desktop**, the team's working version, which is the reference.
Security fixes of the earlier version are applied on top of it: the HTTP proxy sends the session
cookies to the Passbolt server only, a failed sign-in no longer deletes an established account,
request IDs expire, and responses and prompt answers are only delivered to the webview that waits
for them.

The app lives in the system tray: closing the window hides it, and the tray menu offers **Open
Passbolt**, **Lock** and **Quit**.

```mermaid
flowchart LR
  subgraph Rendered["Rendered webview (visible)"]
    UI["React UI from passbolt-styleguide"]
  end
  subgraph Tray["Tray popup (from the tray icon)"]
    QA["ExtQuickAccess from passbolt-styleguide"]
  end
  subgraph Rust["Rust core (Tauri)"]
    RT["RenderedTopicService: validates Rendered and tray"]
    TS["tray_service: icon, menu, popup"]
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
  QA -- "tray-ipc-message" --> RT
  BT -- "tray-ipc-forward" --> QA
  TS -. "shows" .- QA
  BT -- "passbolt.http.fetch" --> HF
  HF -- "HTTPS" --> Server
  BT --- KS
  PS -. "serves the webviews" .- UI
  PS -. "serves the webviews" .- EXT
  PS -. "serves the webviews" .- QA
```

## What is in the box

| Part | What it does | Where |
|---|---|---|
| Rust core | Creates the webviews and the tray icon, serves their assets on `passbolt://`, routes IPC, stores the account in the OS keyring, performs the HTTP requests and keeps the cookies. | `src-tauri/` |
| Background webview | Runs the code of the Passbolt browser extension (controllers, services, OpenPGP) behind polyfills of the WebExtensions APIs. Every API call and every decryption happens here. | `apps/background-webview/` |
| Rendered webview | Draws the Passbolt interface with the React components of `passbolt-styleguide`. It cannot reach the network and never sees the private key. | `apps/rendered-webview/` |
| Tray popup | The quick access view of the browser extension, `ExtQuickAccess`: sign in, search, view and create passwords from the tray. Same limits as Rendered. See [Tray popup webview](webviews/tray-webview.md). | `apps/rendered-webview/index-tray.js` |
| System tray | Keeps the app running when the window is closed; menu **Open Passbolt**, **Lock**, **Quit**; a left click opens the popup. | `src-tauri/src/services/tray_service.rs` |
| Isolation iframe | The Tauri isolation pattern: filters what the webviews may call on the Tauri bridge. See [Isolation](architecture/isolation.md). | `src/isolation/` |

## Principles

- **Two trust levels.** The interfaces (the window and the tray popup) are the most exposed
  surface, so they have no network access and no secrets. The worker holds the key and no
  interface; even it reaches the server only through Rust (`passbolt.http.fetch`), as its CSP
  blocks any other connection.
- **Rust is the only bridge.** Messages are topics (`passbolt.<area>.<verb>`). A topic the Rust
  whitelist does not know is dropped.
- **One origin per webview and per launch.** Each webview loads from
  `passbolt://<uuid>.passbolt.localhost` (`https://passbolt.<uuid>.passbolt.localhost` on Windows),
  with a random UUID and a Content Security Policy built for its mode.
- **Three modes.** `import` on first launch, `auth` to log in, `workspace` once logged in. Each
  mode has its own bundles and CSP. The tray popup keeps one page and follows the mode through
  Background.
- **The account stays in the OS.** The account metadata and the armored private key live in the
  macOS Keychain, the Windows Credential Manager or the Linux Secret Service.

## Next steps

- **Run it locally**: follow [Get started](getting-started/README.md).
- **Understand how it is built**: read the [architecture](architecture/README.md), then
  [IPC and topics](ipc/README.md).
- **See what protects your secrets**: read [Security](security/README.md).
- **Compare with the previous Windows app**: [From the Windows app](windows/README.md) says,
  for each difference, what changed, why, and whether it improved or regressed.
- **See what comes next**: the [roadmap](roadmap/README.md), from the Rust worker on
  `passbolt-sdk` to the next security fixes.
- **Work on the code**: the [webviews](webviews/README.md), the [Rust services](services/README.md)
  and [Contributing](contributing/README.md).
