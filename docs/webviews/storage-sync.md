---
title: Storage sync
sidebar_position: 5
---

# Storage sync

This page explains how the data Background stores reaches the Rendered webview, why it flows one way only, and how `_passbolt_data` survives a mode change.

## Why the two webviews share storage

In the browser extension, the React apps read the extension's local storage directly: the resources list, the folders, the users, the account settings. In the desktop app, Rendered has no access to Background's storage: the two webviews are separate origins. So Background pushes a copy of each write to Rendered, and Rendered reads its copy.

The flow is one way. Rendered never writes back: its `storage.local.set` only changes its own copy.

```mermaid
sequenceDiagram
  participant EXT as Extension code in Background
  participant SP as storagePolyfill
  participant Rust
  participant IPC as Rendered IPCHandler
  participant RS as renderedStore and sessionStorage
  participant UI as React contexts
  EXT->>SP: chrome.storage.local.set resources
  SP->>SP: Map.set, queue update, reset 50 ms timer
  SP->>Rust: passbolt.background.localstorage-update with key and value
  Rust->>Rust: remap to passbolt.rendered.localstorage-update
  alt Background or Rendered not ready
    Rust->>Rust: push to pending_messages
  else both ready
    Rust->>IPC: rendered-ipc-forward
  end
  IPC->>RS: _handleEarlyStorageSync
  IPC->>UI: window storage event with key and newValue
  UI->>RS: storage.local.get key
```
