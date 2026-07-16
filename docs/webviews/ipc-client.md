---
title: JavaScript IPC client
sidebar_position: 6
---

# JavaScript IPC client

This page describes `IPCHandler`, the port object both webviews use to send and receive topics through Tauri events, and the shape of the messages it exchanges.

Each app has its own copy: `apps/background-webview/src/shared/IPCHandler.js` and `apps/rendered-webview/src/shared/IPCHandler.js`. They expose the same API as the port of the browser extension (`on`, `once`, `emit`, `request`), so the extension controllers and the styleguide components work unchanged. What Rust does with the messages is in [IPC](../ipc/README.md).
