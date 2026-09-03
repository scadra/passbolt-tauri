---
title: Architecture
sidebar_position: 1
---

# Architecture

This section explains how Passbolt Desktop is put together, from `main()` to a signed-in workspace.

Passbolt Desktop is a Tauri v2 application, built from the code of passbolt-desktop. A Rust process hosts three webviews: **Rendered**, the visible window with the React interface of `passbolt-styleguide`; **Background**, a hidden window that runs `passbolt-browser-extension` and OpenPGP.js and holds the private key; and the **tray popup**, the quick access view that opens from the system tray icon. The webviews never talk directly. Each emits messages to Rust, which checks who sent them and what they are, then forwards them or handles them itself. Rust also serves every page from the binary through a `passbolt://` protocol, keeps the account in the OS keyring, and proxies every API request Background makes to the Passbolt server.

The application runs in one of three modes, **import**, **auth** and **workspace**, each with its own pair of pages. Changing mode means navigating Rendered and Background; the popup keeps its page. Closing the window hides it: the tray icon keeps the process running until **Quit**.

## Pages

| Page | What you learn |
|---|---|
| [Overview](overview.md) | The three webviews and the tray, a diagram of every component, and their responsibilities. |
| [Isolation](isolation.md) | What isolation means here: the webviews kept apart, and the Tauri isolation pattern that filters and encrypts every call to Rust. |
| [Repository layout](repository-layout.md) | Every top-level folder, the tooling files, and every module of the Rust crate. |
| [Startup sequence](startup-sequence.md) | From `main()` to the webviews ready: tray, listeners, mode choice, webview creation, ready handshake. |
| [Modes](modes.md) | Import, auth and workspace: bundles, triggers, transitions, how a switch works, and the tray popup across modes. |
| [The passbolt:// protocol](protocol-and-content-serving.md) | UUID origins, request routing, embedded assets, generated index pages, CSP, assets over IPC. |
| [Webview lifecycle and navigation](webview-lifecycle.md) | Window creation, hardening, IPC listeners, readiness flags, buffering, close and hide, the system tray menu, navigation guards. |
| [Application state](application-state.md) | Every module and field of `AppState`, its locking, and who reads and writes it. |
| [Tauri configuration](tauri-configuration.md) | `tauri.conf.json`, the three capabilities, the isolation pattern, plugins, `Cargo.toml` and its features, keyring backends. |
| [Account lifecycle](account-lifecycle.md) | Import, sign-in, MFA, workspace, logout, Lock and session expiry, end to end. |
| [Error handling and logging](error-handling-and-logging.md) | `AppError`, how failures are reported, log prefixes and levels, `debug_service`, the JS `Logger`. |

## At a glance

```mermaid
flowchart LR
  RV["Rendered webview: React UI"] -- "rendered-ipc-message" --> RUST["Rust core"]
  RUST -- "rendered-ipc-forward" --> RV
  BG["Background webview: extension + OpenPGP"] -- "background-ipc-message" --> RUST
  RUST -- "background-ipc-forward" --> BG
  RUST -- "passbolt:// pages and bundles" --> RV
  RUST -- "passbolt:// pages and bundles" --> BG
  TR["Tray popup: ExtQuickAccess"] -- "tray-ipc-message" --> RUST
  RUST -- "tray-ipc-forward" --> TR
  ICON["System tray icon: Open, Lock, Quit"] -- "menu and clicks" --> RUST
  RUST -- "HTTPS proxy" --> SRV[("Passbolt server")]
  RUST -- "account-metadata, account-secret" --> KR[("OS keyring")]
```

The security model behind these choices is in the [security section](../security/README.md).

## Next steps

- [Overview](overview.md)
- [Tray popup webview](../webviews/tray-webview.md)
- [IPC](../ipc/README.md)
- [Webviews](../webviews/README.md)
- [Services](../services/README.md)
