---
title: Request and response
sidebar_position: 4
---

# Request and response

This page explains how a reply finds its request: the `requestId`, the one-shot whitelist in Rust, and the requests Rust holds back to post-process.

## The rule: the reply topic is the request ID

A request carries a fresh UUID in `requestId`. The receiver answers with a message whose `topic` is that UUID and whose `status` is `SUCCESS` or `ERROR`. The sender has registered a one-time listener on that UUID (`IPCHandler.once(requestId, ...)`), which resolves or rejects the Promise.

Rust sits in the middle and decides whether a reply may pass. That state lives in `IpcState` (`src-tauri/src/state/ipc_state.rs`), field `ipc` of `AppState`.

## The four collections of `IpcState`

| Field | Type | Holds | Filled by | Emptied by |
|---|---|---|---|---|
| `request_ids` | `Mutex<HashMap<String, Instant>>` | Requests of Rendered (and of Rust) waiting for an answer from Background. | `add_request_id` | `proceed_request_id`, `claim_response`, TTL cleanup |
| `background_request_ids` | `Mutex<HashMap<String, Instant>>` | Requests of Background waiting for an answer from the user in Rendered. | `add_background_request_id` | `proceed_background_request_id`, TTL cleanup |
| `pending_requests` | `Mutex<HashMap<String, String>>` | Request ID to original topic, for replies Rust must post-process. | `add_pending_request` | `claim_response`, `take_pending_request_by_topic`, `remove_pending_request` |
| `pending_messages` | `Mutex<Vec<IpcMessage>>` | Messages for Rendered held while it is not ready. | `push_pending_message` | `drain_pending_messages`, `clear_pending_messages` |

`pending_messages` is covered in [Buffering and the ready handshake](buffering-and-ready.md).
