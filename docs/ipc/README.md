---
title: IPC and topics
sidebar_position: 1
---

# IPC and topics

This section explains how the two webviews talk to each other through Rust: the events, the message envelope, the routing rules, and every topic.

## In short

- The visible UI (Rendered) and the hidden worker (Background) never talk directly. Each one emits on its own Tauri event, `rendered-ipc-message` or `background-ipc-message`, and Rust forwards with `emit_to` on `background-ipc-forward` or `rendered-ipc-forward`.
- Every message is one JSON envelope, `IpcMessage`: `topic`, `status`, `message`, `requestId`, `withMultipleParam`.
- A topic is a string such as `passbolt.resources.find-details`. Rust knows 155 of them: 137 entries in 33 `define_topics!` modules and 21 native constants of `config.rs`.
- From Rendered, Rust lets through only known topics that are not reserved (22 reserved topics), and only UUID request IDs.
- A response travels with the request ID as its topic. Rust forwards it only if it registered that ID, and only once.
- Rust acts on 20 topics itself (readiness, login, MFA, logout, account import, keyring writes, clipboard, downloads, cookies, the HTTP proxy, assets, reload) and relays 9 more from Background to the UI (storage sync, progress dialog, prompts).
- Messages for Rendered wait in a buffer until Rendered says it is ready. Messages for a Background page that is loading are dropped.
- In JS, both webviews use `IPCHandler`, which offers the `port` API of the browser extension: `on`, `once`, `emit`, `request`.

## Pages

| Page | What you find there |
|---|---|
| [Traffic overview](overview.md) | The parties, the four event names, the files, one round trip as a sequence diagram. |
| [Wire envelope](wire-envelope.md) | Every field of `IpcMessage`, the array convention, JSON examples, how JS spreads the envelope into arguments. |
| [Request and response](request-response.md) | `requestId`, the one-shot whitelist, the TTL, the prompts of Background, the requests Rust post-processes or answers. |
| [Rendered to Background](rendered-to-background.md) | The checks of `RenderedTopicService`, the reserved topics, the topics Rust handles for Rendered. |
| [Background to Rendered](background-to-rendered.md) | `BackgroundTopicService`, one row per native topic, the relay and response forwarding. |
| [Buffering and the ready handshake](buffering-and-ready.md) | The readiness flags, the buffer, the bilateral handshake, the login to workspace transition, the storage sync. |
| [JS IPC API](js-ipc-api.md) | `IPCHandler`: `on`, `once`, `emit`, `request`, `destroy`, and the code that wraps it. |
| [Topic system](topic-system.md) | The `define_topics!` macro, the 33 modules, the native constants, `AllowedTopics`. |
| [Topic catalog](topic-catalog.md) | Every topic string, by module, with what Rust does with it. |
| [Add a topic](add-a-topic.md) | A step-by-step guide, from the declaration to the tests. |
| [Isolation hook and capabilities](isolation-hook.md) | The JS-side filters: the isolation hook, the capabilities, the IPC part of the CSP. |

## Related

- [Architecture](../architecture/README.md)
- [Webviews](../webviews/README.md)
- [Services](../services/README.md)
- [Security](../security/README.md)
