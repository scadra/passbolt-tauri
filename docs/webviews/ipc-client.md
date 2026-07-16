---
title: JavaScript IPC client
sidebar_position: 6
---

# JavaScript IPC client

This page describes `IPCHandler`, the port object both webviews use to send and receive topics through Tauri events, and the shape of the messages it exchanges.

Each app has its own copy: `apps/background-webview/src/shared/IPCHandler.js` and `apps/rendered-webview/src/shared/IPCHandler.js`. They expose the same API as the port of the browser extension (`on`, `once`, `emit`, `request`), so the extension controllers and the styleguide components work unchanged. What Rust does with the messages is in [IPC](../ipc/README.md).

## Channels

| | Background | Rendered |
|---|---|---|
| Sends on | `background-ipc-message` | `rendered-ipc-message` |
| Listens on | `background-ipc-forward` | `rendered-ipc-forward` |
| Instance | Singleton, `IPCHandler.getInstance()` | `new IPCHandler()` in each entry point |
| On start | Emits `passbolt.background.listener-ready` | Nothing |
| Before a response | Flushes the storage polyfill | Nothing |
| On storage topics | Nothing | Writes `renderedStore` first (`_handleEarlyStorageSync`) |

Both use `listen` and `emit` from `@tauri-apps/api/event`. These are the only Tauri calls the isolation hook lets through, with `unlisten` and the opener.
