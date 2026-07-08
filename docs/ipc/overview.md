---
title: Traffic overview
sidebar_position: 2
---

# Traffic overview

This page shows how a message travels between the two webviews and Rust, with the four event names and one full round trip.

## The three parties

| Party | Label | Role on the wire |
|---|---|---|
| Rendered | `rendered-webview` | The visible React UI. Sends requests, receives responses, storage updates and prompts. |
| Background | `background-webview` | The hidden worker running `passbolt-browser-extension`. Answers requests, calls the API through Rust, sends storage updates. |
| Rust | the Tauri process | Receives every message, validates it, handles some topics itself, and forwards the rest to the other webview. |

The two webviews never talk to each other directly. Every message goes through Rust.

## The four event names

The IPC rides on the Tauri event system (`@tauri-apps/api/event`). The event names are constants in `src-tauri/src/config.rs`.

| Constant | Event name | Direction | Who emits | Who listens |
|---|---|---|---|---|
| `RENDERED_IPC_MESSAGE` | `rendered-ipc-message` | Rendered to Rust | Rendered JS (`emit`) | Rust, `register_rendered_listener` |
| `BACKGROUND_IPC_MESSAGE` | `background-ipc-message` | Background to Rust | Background JS (`emit`) | Rust, `register_background_listener` |
| `RENDERED_IPC_FORWARD` | `rendered-ipc-forward` | Rust to Rendered | Rust (`emit_to("rendered-webview", ...)`) | Rendered `IPCHandler` |
| `BACKGROUND_IPC_FORWARD` | `background-ipc-forward` | Rust to Background | Rust (`emit_to("background-webview", ...)`) | Background `IPCHandler` |

```mermaid
flowchart LR
  RV["Rendered webview"] -- "rendered-ipc-message" --> RT["RenderedTopicService"]
  RT -- "background-ipc-forward" --> BG["Background webview"]
  BG -- "background-ipc-message" --> BT["BackgroundTopicService"]
  BT -- "rendered-ipc-forward" --> RV
  RT -. "native topics" .-> RN["rendered_handlers.rs"]
  BT -. "native topics" .-> BN["background_handlers.rs"]
```

## The Rust side, file by file

| File | What it does |
|---|---|
| `src-tauri/src/services/ipc_listener_service.rs` | Registers one listener per webview (`webview.listen`), parses the JSON payload into an `IpcMessage`, calls the topic service. |
| `src-tauri/src/services/rendered_topic_service.rs` | `RenderedTopicService::handle`: validates messages from Rendered (whitelist, reserved topics, `requestId` format) and routes them. Also holds `is_valid_uuid`. |
| `src-tauri/src/services/background_topic_service.rs` | `BackgroundTopicService::handle`: routes messages from Background, handles the native topics, forwards responses. |
| `src-tauri/src/services/topics/handlers.rs` | `forward_to_rendered`, `forward_to_background`, `buffer_or_forward_to_rendered`, `navigate_webview`. |
| `src-tauri/src/services/topics/rendered_handlers.rs` | Handlers for the topics Rust answers for Rendered: ready, asset fetch, reload, RBAC. |
| `src-tauri/src/services/topics/background_handlers.rs` | Handlers for the topics Rust answers for Background: ready, login, MFA, account, vault writes, clipboard, download, cookie, HTTP fetch, prompts, responses. |
| `src-tauri/src/models/ipc_message.rs` | `IpcMessage`, the wire envelope, and `unwrap_ipc_array`. |
| `src-tauri/src/models/messaging.rs` | `AllowedTopics`, the whitelist and the reserved topics. |
| `src-tauri/src/state/ipc_state.rs` | `IpcState`: request IDs, pending requests, the message buffer. |
| `src-tauri/src/topics/*.rs` | 33 topic modules declared with `define_topics!`. |

## The JS side

| File | What it does |
|---|---|
| `apps/rendered-webview/src/shared/IPCHandler.js` | Listens on `rendered-ipc-forward`, emits on `rendered-ipc-message`. One instance per page, created in `index-import.js`, `index-auth.js`, `index-workspace.js` and passed as the `port` prop. |
| `apps/background-webview/src/shared/IPCHandler.js` | Listens on `background-ipc-forward`, emits on `background-ipc-message`. A singleton (`IPCHandler.getInstance()`) wrapped as `worker.port`. |
| `src/isolation/index.js` | The Tauri isolation hook. Only lets the event commands and the four event names through, and checks the envelope shape. |
