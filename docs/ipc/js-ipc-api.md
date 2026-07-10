---
title: JS IPC API
sidebar_position: 8
---

# JS IPC API

This page documents `IPCHandler`, the class each webview uses to send and receive IPC messages, with the code that wraps it.

## Two copies of one class

| File | Listens on | Emits on | Instance |
|---|---|---|---|
| `apps/rendered-webview/src/shared/IPCHandler.js` | `rendered-ipc-forward` | `rendered-ipc-message` | `new IPCHandler()` in `index-import.js`, `index-auth.js`, `index-workspace.js`, passed to the React app as the `port` prop. |
| `apps/background-webview/src/shared/IPCHandler.js` | `background-ipc-forward` | `background-ipc-message` | `IPCHandler.getInstance()`, a singleton, wrapped as `{port: IPCHandler.getInstance()}` in `main-import.js`, `main-auth.js`, `main-workspace.js`. |

The API is the `port` API of the passbolt browser extension (`on`, `once`, `emit`, `request`), so the controllers of `passbolt-browser-extension` and the components of `passbolt-styleguide` run unchanged. The two copies differ in a few points, listed at the end of this page.

Both import `listen` and `emit` from `@tauri-apps/api/event`, and `v4` from `uuid`.

## Constructor and `initListener`

The constructor sets up the listener table and the request queue, then calls `initListener()`, which:

1. Calls `listen("<webview>-ipc-forward", event => this._onMessage(event))` and keeps the unlisten function in `_globalUnlisten`.
2. Adds a `beforeunload` listener that calls `destroy()`, so that the listener of the old page does not leak across mode transitions.
3. In Background only: emits `{topic: "passbolt.background.listener-ready"}`. Rust answers with the account kit. See [Buffering and the ready handshake](buffering-and-ready.md).

Background uses a singleton to avoid two `listener-ready` signals and a double account kit delivery.
