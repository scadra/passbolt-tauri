---
title: IPC and topics
sidebar_position: 1
---

# IPC and topics

This section explains how the three webviews talk to each other through Rust: the event channels, the message envelope, the routing rules, and every topic.

## In short

- The visible UI (Rendered), the tray popup (Tray) and the hidden worker (Background) never talk directly. Each one emits on its own Tauri event: `rendered-ipc-message`, `tray-ipc-message` or `background-ipc-message`. Rust forwards with `emit_to` on `rendered-ipc-forward`, `tray-ipc-forward` or `background-ipc-forward`.
- The channel names the sender: Rust registers one listener per `*-ipc-message` channel and tags each request with its `WebviewOrigin` (`Rendered` or `Tray`), so that the answer of Background goes back to the webview that asked.
- Every message is one JSON envelope, `IpcMessage`: `topic`, `status`, `message`, `requestId`, `withMultipleParam`.
- A topic is a string such as `passbolt.resources.find-details`. Rust knows 171 of them: 153 entries in 37 `define_topics!` modules (152 distinct strings) and 21 native constants of `config.rs`, two of which repeat a module entry.
- From Rendered and the tray, Rust lets through only known topics that are not reserved (22 reserved topics), and only UUID request IDs.
- A response travels with the request ID as its topic. Rust forwards it only if it registered that ID less than 30 minutes ago, only once, and only to the webview that sent the request. A response nobody waits for is dropped.
- From Background, Rust acts on 17 topics itself (readiness, login, MFA, logout, account import, keyring writes, clipboard, downloads, cookies, the HTTP proxy) and relays 9 more to the UI (storage sync, progress dialog, prompts). From Rendered and the tray, it answers 10 topics itself (readiness, assets, reload, the tray window) and post-processes one (`passbolt.rbacs.find-me`).
- Messages for Rendered wait in a buffer until Rendered is ready; storage updates for the tray wait in a buffer of their own. Messages for a Background page that is loading are dropped.
- In JS, every webview uses an `IPCHandler`, which offers the `port` API of the browser extension: `on`, `once`, `emit`, `request`.

## Pages

| Page | What you find there |
|---|---|
| [Traffic overview](overview.md) | The parties, the six event channels, `WebviewOrigin`, the files, one round trip as a sequence diagram. |
| [Wire envelope](wire-envelope.md) | Every field of `IpcMessage`, the array convention, JSON examples, how JS spreads the envelope into arguments. |
| [Request and response](request-response.md) | `requestId` and its origin, the one-shot whitelist, the TTL, `claim_response`, the prompts of Background, the requests Rust post-processes or answers. |
| [Rendered and tray to Background](rendered-to-background.md) | The checks of `RenderedTopicService` for both webviews, the reserved topics, the topics Rust handles for Rendered and the tray. |
| [Background to Rendered](background-to-rendered.md) | `BackgroundTopicService`, one row per native topic, the relay and response forwarding. |
| [Buffering and the ready handshake](buffering-and-ready.md) | The readiness flags, the two buffers, the handshakes of Rendered and of the tray, the login to workspace transition, the storage sync. |
| [JS IPC API](js-ipc-api.md) | The `IPCHandler` of each webview: `on`, `once`, `emit`, `request`, `destroy`, the logging with `describeMessage` and `Logger`, and the code that wraps it. |
| [Topic system](topic-system.md) | The `define_topics!` macro, the 37 modules, the native constants, `AllowedTopics`, the JS topic files. |
| [Topic catalog](topic-catalog.md) | Every topic string, by module, with what Rust does with it. |
| [Add a topic](add-a-topic.md) | A step-by-step guide, from the declaration to the tests. |
| [Isolation hook and capabilities](isolation-hook.md) | The JS-side filters: the isolation hook, the capabilities of the three webviews, the IPC part of the CSP. |

## Related

- [Architecture](../architecture/README.md)
- [Webviews](../webviews/README.md)
- [Services](../services/README.md)
- [Security](../security/README.md)
