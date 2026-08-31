---
title: Traffic overview
sidebar_position: 2
---

# Traffic overview

This page shows how a message travels between the three webviews and Rust, with the six event channels, the origin tag of a request, and one full round trip.

## The four parties

| Party | Label | Role on the wire |
|---|---|---|
| Rendered | `rendered-webview` | The visible React UI of the main window. Sends requests, receives responses, storage updates and prompts. |
| Tray | `tray-popup` | The quick access popup opened from the system tray icon. Runs `ExtQuickAccess` of `passbolt-styleguide` (`apps/rendered-webview/index-tray.js`). Sends requests, receives responses and storage updates. |
| Background | `background-webview` | The hidden worker running `passbolt-browser-extension`. Answers requests, calls the API through Rust, sends storage updates. |
| Rust | the Tauri process | Receives every message, validates it, handles some topics itself, and forwards the rest to the right webview. |

The webviews never talk to each other directly. Every message goes through Rust. The labels are the constants `RENDERED_WEBVIEW_LABEL`, `TRAY_WEBVIEW_LABEL` and `BACKGROUND_WEBVIEW_LABEL` of `src-tauri/src/config.rs`.

## The six event channels

The IPC rides on the Tauri event system (`@tauri-apps/api/event`). Each webview has its own pair of channels, declared in `src-tauri/src/config.rs`.

| Constant | Event name | Direction | Who emits | Who listens |
|---|---|---|---|---|
| `RENDERED_IPC_MESSAGE` | `rendered-ipc-message` | Rendered to Rust | Rendered `IPCHandler` | Rust, `register_rendered_listener` |
| `TRAY_IPC_MESSAGE` | `tray-ipc-message` | Tray to Rust | Tray `IPCHandler` | Rust, `register_tray_listener` |
| `BACKGROUND_IPC_MESSAGE` | `background-ipc-message` | Background to Rust | Background `IPCHandler`, storage polyfill | Rust, `register_background_listener` |
| `RENDERED_IPC_FORWARD` | `rendered-ipc-forward` | Rust to Rendered | Rust, `emit_to("rendered-webview", ...)` | Rendered `IPCHandler` |
| `TRAY_IPC_FORWARD` | `tray-ipc-forward` | Rust to Tray | Rust, `emit_to("tray-popup", ...)` | Tray `IPCHandler` |
| `BACKGROUND_IPC_FORWARD` | `background-ipc-forward` | Rust to Background | Rust, `emit_to("background-webview", ...)` | Background `IPCHandler` |

```mermaid
flowchart LR
  RV["Rendered webview"] -- "rendered-ipc-message" --> RT["RenderedTopicService, origin Rendered"]
  TR["Tray popup"] -- "tray-ipc-message" --> TT["RenderedTopicService, origin Tray"]
  RT -- "background-ipc-forward" --> BG["Background webview"]
  TT -- "background-ipc-forward" --> BG
  BG -- "background-ipc-message" --> BT["BackgroundTopicService"]
  BT -- "rendered-ipc-forward" --> RV
  BT -- "tray-ipc-forward" --> TR
  RT -. "native topics" .-> RN["rendered_handlers.rs, tray_handlers.rs"]
  TT -. "native topics" .-> RN
  BT -. "native topics" .-> BN["background_handlers.rs"]
```

## Why one channel pair per webview

`register_listeners` (`src-tauri/src/services/ipc_listener_service.rs`) runs once, in the `setup` of `src-tauri/src/main.rs`, and registers one `app.listen` per `*-ipc-message` channel. The listener that fires knows which webview the event came from, because each webview emits on its own channel name.

The JS `emit` of Tauri broadcasts to every listener of an event name, and `webview.listen` filters on the target of an event, not on its source. When the main window and the tray popup shared `rendered-ipc-message`, every emit ran both handlers, and a request such as `passbolt.auth.login` ran twice (the second stage 2 POST got a 409). The module comment of `ipc_listener_service.rs` records this history.

:::caution
The channel name is the only identity Rust has for a sender. Nothing in the isolation hook or in the capabilities binds a channel to a webview: see [Isolation hook and capabilities](isolation-hook.md).
:::

## `WebviewOrigin`: where the answer goes

Rendered and the tray speak the same topics and go through the same service, `RenderedTopicService`. Its `handle` takes a `WebviewOrigin` (`src-tauri/src/state/ipc_state.rs`):

| Variant | Passed by | Answers go to |
|---|---|---|
| `WebviewOrigin::Rendered` | `register_rendered_listener` | `forward_to_rendered`, event `rendered-ipc-forward` |
| `WebviewOrigin::Tray` | `register_tray_listener` | `forward_to_tray`, event `tray-ipc-forward` |

When a request passes, `add_request_id(id, origin)` stores the origin with the request ID. When Background answers, `claim_response` returns it, and `forward_to_origin` (`src-tauri/src/services/topics/handlers.rs`) picks the channel. Background itself has no origin: it has its own service, `BackgroundTopicService`.

## The Rust side, file by file

| File | What it does |
|---|---|
| `src-tauri/src/services/ipc_listener_service.rs` | `register_listeners`: one `app.listen` per channel, parses the JSON payload into an `IpcMessage` (`parse_ipc_payload`), calls the topic service with the origin. |
| `src-tauri/src/services/rendered_topic_service.rs` | `RenderedTopicService::handle`: validates messages from Rendered and the tray (whitelist, reserved topics, `requestId` format) and routes them. Also holds `is_valid_uuid`. |
| `src-tauri/src/services/background_topic_service.rs` | `BackgroundTopicService::handle`: routes messages from Background, handles the native topics, forwards responses. |
| `src-tauri/src/services/topics/handlers.rs` | `forward_to_rendered`, `forward_to_tray`, `forward_to_origin`, `forward_to_background`, `buffer_or_forward_to_rendered`, `navigate_webview`. |
| `src-tauri/src/services/topics/rendered_handlers.rs` | Handlers for the topics Rust answers for Rendered and the tray: ready, asset fetch, reload, RBAC, the tray window actions. |
| `src-tauri/src/services/topics/tray_handlers.rs` | `handle_tray_ready` and `handle_update_window_height`. |
| `src-tauri/src/services/topics/background_handlers.rs` | Handlers for the topics Rust answers for Background: ready, login, MFA, account, vault writes, clipboard, download, cookie, HTTP fetch, prompts, responses. |
| `src-tauri/src/models/ipc_message.rs` | `IpcMessage`, the wire envelope, and `unwrap_ipc_array`. |
| `src-tauri/src/models/messaging.rs` | `AllowedTopics`, the whitelist and the reserved topics. |
| `src-tauri/src/state/ipc_state.rs` | `IpcState`, `WebviewOrigin`, `ClaimedResponse`: request IDs, pending requests, the two message buffers. |
| `src-tauri/src/topics/*.rs` | 37 topic modules declared with `define_topics!`. |

## The JS side

| File | What it does |
|---|---|
| `apps/rendered-webview/src/shared/IPCHandler.js` | Listens on a forward channel and emits on a message channel, `rendered-ipc-*` by default. One instance per page: `new IPCHandler()` in `index-import.js`, `index-auth.js`, `index-workspace.js`, and `new IPCHandler({forwardEvent: "tray-ipc-forward", messageEvent: "tray-ipc-message", debugLabel: "tray"})` in `index-tray.js`. |
| `apps/background-webview/src/shared/IPCHandler.js` | Listens on `background-ipc-forward`, emits on `background-ipc-message`. A singleton (`IPCHandler.getInstance()`) wrapped as `worker.port`. |
| `src/isolation/index.js` | The Tauri isolation hook. Only lets the event commands and the opener through, only the six event names, and checks the envelope shape. |

## One round trip, end to end

The example is a request from the UI for the organization settings, `passbolt.organization-settings.get`, as `AppAuthentication.js` sends it. A request from the tray takes the same path with `tray-ipc-message`, origin `Tray` and `tray-ipc-forward`.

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
  RL->>RTS: handle(app, state, ipc, WebviewOrigin::Rendered)
  RTS->>RTS: is_allowed_from_rendered(topic)
  RTS->>RTS: is_valid_uuid(requestId)
  RTS->>ST: add_request_id(requestId, Rendered)
  RTS->>BG: forward_to_background, event "background-ipc-forward"
  BG->>BG: listener(requestId, ...args) of the extension
  BG->>BG: chrome.storage.local._flush() before a response
  BG->>BTS: emit "background-ipc-message" with topic = requestId, status SUCCESS
  BTS->>BTS: topic is not a known topic, is_valid_uuid(topic)
  BTS->>ST: claim_response(requestId), one-shot, returns origin Rendered
  BTS->>UI: forward_to_origin, event "rendered-ipc-forward"
  UI->>UI: once listener for requestId resolves the Promise
```

The key points:

1. The reply topic **is** the `requestId`. Background answers with `worker.port.emit(requestId, "SUCCESS", result)`.
2. Rust only forwards a reply whose ID it registered when the request passed, only once, and only to the webview that sent the request.
3. Rust never reads the payload of a business request: it routes on `topic` and `requestId`.

## Messages that do not follow the round trip

- **Native topics**: Rust handles them itself and does not forward them, or forwards them after doing something. See [Background to Rendered](background-to-rendered.md) and [Rendered and tray to Background](rendered-to-background.md).
- **Requests to Rust**: Background calls `request("passbolt.http.fetch", ...)` or `request("passbolt.background.get-cookie", ...)`; Rendered and the tray call `request("passbolt.rendered.asset-fetch", ...)`. Rust answers directly with `IpcMessage::success`.
- **Requests from Background to the user**: `passbolt.passphrase.request` and `passbolt.folders.move-strategy.request` go from Background to Rendered, and only Rendered may answer. See [Request and response](request-response.md).
- **Events**: storage sync (`passbolt.background.localstorage-*`) flows from Background to Rendered and to the tray, progress dialogs (`passbolt.progress.*`) to Rendered only, with no answer.
- **The tray menu**: **Open Passbolt**, **Lock** and **Quit** (`src-tauri/src/services/tray_service.rs`) call Rust directly, with no IPC message. **Lock** runs `auth_service::logout`.

## Related

- [Wire envelope](wire-envelope.md)
- [Request and response](request-response.md)
- [Buffering and the ready handshake](buffering-and-ready.md)
- [Architecture](../architecture/README.md)
