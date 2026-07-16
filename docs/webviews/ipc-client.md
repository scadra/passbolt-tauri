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

## Message envelope

Every message is one JSON object. Rust deserialises it into `IpcMessage` (`src-tauri/src/models/ipc_message.rs`).

| Field | Type | Meaning |
|---|---|---|
| `topic` | string | The topic, such as `passbolt.resources.update-local-storage`. For a response, the request ID. |
| `requestId` | string, optional | A UUID v4 from `uuid`, set by `request()`. |
| `status` | `"SUCCESS"`, `"ERROR"` or `null` | Set on responses. |
| `message` | any | The payload. For a request, the array of arguments. |
| `withMultipleParam` | boolean, optional | Legacy: `message` is a JSON string of an argument array. |

```json title="A request from Rendered"
{
  "topic": "passbolt.secret.find-by-resource-id",
  "requestId": "6f1c2a4e-8b0d-4c3e-9f7a-1d2e3f4a5b6c",
  "message": ["8e3874ae-4b40-590b-968a-418f704b9d9a"]
}
```

```json title="The response from Background"
{
  "topic": "6f1c2a4e-8b0d-4c3e-9f7a-1d2e3f4a5b6c",
  "status": "SUCCESS",
  "message": {"password": "..."}
}
```
