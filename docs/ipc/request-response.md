---
title: Request and response
sidebar_position: 4
---

# Request and response

This page explains how a reply finds its request: the `requestId`, the one-shot whitelist in Rust, and the requests Rust holds back to post-process.

## The rule: the reply topic is the request ID

A request carries a fresh UUID in `requestId`. The receiver answers with a message whose `topic` is that UUID and whose `status` is `SUCCESS` or `ERROR`. The sender has registered a one-time listener on that UUID (`IPCHandler.once(requestId, ...)`), which resolves or rejects the Promise.

Rust sits in the middle and decides whether a reply may pass. That state lives in `IpcState` (`src-tauri/src/state/ipc_state.rs`), field `ipc` of `AppState`.
