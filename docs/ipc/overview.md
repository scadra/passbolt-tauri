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
