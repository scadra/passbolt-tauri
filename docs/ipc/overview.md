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

## One round trip, end to end

The example is a request from the UI for the organization settings, `passbolt.organization-settings.get`, as `AppAuthentication.js` sends it.

```mermaid
sequenceDiagram
  autonumber
  participant UI as Rendered IPCHandler
  participant ISO as Isolation hook
  participant RL as Rust rendered listener
  participant RTS as RenderedTopicService
  participant ST as IpcState
  participant BG as Background IPCHandler + extension
  participant BTS as BackgroundTopicService

  UI->>UI: request("passbolt.organization-settings.get"), requestId = uuidv4()
  UI->>UI: once(requestId, callback)
  UI->>ISO: emit "rendered-ipc-message" with topic, requestId, message []
  ISO->>ISO: command, event name and envelope shape checked
  ISO->>RL: event delivered
  RL->>RL: parse_ipc_payload into IpcMessage
  RL->>RTS: handle(app, state, ipc)
  RTS->>RTS: is_allowed_from_rendered(topic)
  RTS->>RTS: is_valid_uuid(requestId)
  RTS->>ST: add_request_id(requestId)
  RTS->>BG: forward_to_background, event "background-ipc-forward"
  BG->>BG: listener(requestId, ...args) of the extension
  BG->>BG: chrome.storage.local._flush() before a response
  BG->>BTS: emit "background-ipc-message" with topic = requestId, status SUCCESS
  BTS->>BTS: topic is not a known topic, is_valid_uuid(topic)
  BTS->>ST: claim_response(requestId), one-shot
  BTS->>UI: forward_to_rendered, event "rendered-ipc-forward"
  UI->>UI: once listener for requestId resolves the Promise
```

The key points:

1. The reply topic **is** the `requestId`. Background answers with `worker.port.emit(requestId, "SUCCESS", result)`.
2. Rust only forwards a reply whose ID it registered when the request passed, and only once.
3. Rust never reads the payload of a business request: it routes on `topic` and `requestId`.

## Messages that do not follow the round trip

- **Native topics**: Rust handles them itself and does not forward them, or forwards them after doing something. See [Background to Rendered](background-to-rendered.md) and [Rendered to Background](rendered-to-background.md).
- **Requests to Rust**: Background calls `request("passbolt.http.fetch", ...)` or `request("passbolt.background.get-cookie", ...)`; Rendered calls `request("passbolt.rendered.asset-fetch", ...)`. Rust answers directly with `IpcMessage::success`.
- **Requests from Background to the user**: `passbolt.passphrase.request` and `passbolt.folders.move-strategy.request` go from Background to Rendered, and the answer comes back. See [Request and response](request-response.md).
- **Events**: storage sync (`passbolt.background.localstorage-*`) and progress dialogs (`passbolt.progress.*`) flow from Background to Rendered with no answer.

## Related

- [Wire envelope](wire-envelope.md)
- [Request and response](request-response.md)
- [Buffering and the ready handshake](buffering-and-ready.md)
- [Architecture](../architecture/README.md)
