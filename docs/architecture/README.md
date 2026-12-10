---
title: Architecture
sidebar_position: 1
---

# Architecture

This section explains how Passbolt Desktop is put together, from `main()` to a signed-in workspace.

Passbolt Desktop is a Tauri v2 application. A Rust process hosts two webviews: **Rendered**, the visible window with the React interface of `passbolt-styleguide`, and **Background**, a hidden window that runs `passbolt-browser-extension` and OpenPGP.js and holds the private key. The two webviews never talk directly. Each emits messages to Rust, which checks who sent them and what they are, then forwards them or handles them itself. Rust also serves every page from the binary through a `passbolt://` protocol, keeps the account in the OS keyring, and proxies every API request Background makes to the Passbolt server.

The application runs in one of three modes, **import**, **auth** and **workspace**, each with its own pair of pages. Changing mode means navigating both webviews.

## Pages

| Page | What you learn |
|---|---|
| [Overview](overview.md) | The dual-webview model, a diagram of every component, and their responsibilities. |
| [Isolation](isolation.md) | What isolation means here: the two webviews kept apart, and the Tauri isolation pattern that filters and encrypts every call to Rust. |
| [Repository layout](repository-layout.md) | Every top-level folder and every module of the Rust crate. |
| [Startup sequence](startup-sequence.md) | From `main()` to both webviews ready: mode choice, webview creation, ready handshake. |
| [Modes](modes.md) | Import, auth and workspace: bundles, triggers, transitions and how a switch works. |
| [The passbolt:// protocol](protocol-and-content-serving.md) | UUID origins, request routing, embedded assets, generated index pages, CSP, assets over IPC. |
| [Webview lifecycle and navigation](webview-lifecycle.md) | Window creation, hardening, IPC listeners, readiness flags, buffering, navigation guards. |
| [Application state](application-state.md) | Every struct and field of `AppState`, its locking, and who reads and writes it. |
| [Tauri configuration](tauri-configuration.md) | `tauri.conf.json`, capabilities, the isolation pattern, plugins, `Cargo.toml`, keyring backends. |
| [Account lifecycle](account-lifecycle.md) | Import, sign-in, MFA, workspace, logout and session expiry, end to end. |
| [Error handling and logging](error-handling-and-logging.md) | `AppError`, how failures are reported, log prefixes and levels. |

## At a glance

```mermaid
flowchart LR
  RV["Rendered webview: React UI"] -- "rendered-ipc-message" --> RUST["Rust core"]
  RUST -- "rendered-ipc-forward" --> RV
  BG["Background webview: extension + OpenPGP"] -- "background-ipc-message" --> RUST
  RUST -- "background-ipc-forward" --> BG
  RUST -- "passbolt:// pages and bundles" --> RV
  RUST -- "passbolt:// pages and bundles" --> BG
  RUST -- "HTTPS proxy" --> SRV[("Passbolt server")]
  RUST -- "account-metadata, account-secret" --> KR[("OS keyring")]
```

The security model behind these choices is in the [security section](../security/README.md).

## Next steps

- [Overview](overview.md)
- [IPC](../ipc/README.md)
- [Webviews](../webviews/README.md)
- [Services](../services/README.md)
