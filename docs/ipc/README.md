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
