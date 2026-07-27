---
title: Webview isolation
sidebar_position: 3
---

# Webview isolation

See how the two webviews are kept apart: the Tauri isolation pattern, the capabilities, the per-webview IPC listeners and the native hardening applied before a webview is shown.

## Layers at a glance

| Layer | Where | What it does |
|---|---|---|
| Isolation pattern | `src-tauri/tauri.conf.json`, `src/isolation/index.js` | Every IPC call from a webview passes through a sandboxed iframe that can rewrite or drop it. |
| Capabilities | `src-tauri/capabilities/*.json` | Grant each webview label its Tauri permissions. |
| Unique origins | `NavigationState`, `local_folder_service.rs` | Each webview gets a random UUID host, so they never share an origin. |
| Per-webview listeners | `src-tauri/src/services/ipc_listener_service.rs` | Register the Rendered and Background handlers on their own webview. |
| Native hardening | `src-tauri/src/services/webview_security.rs` | Disable browser features on the platform webview. |
| JS hardening | `apps/*/src/polyfill/browserSecurityPolyfill.js` | Block browser shortcuts and the native context menu. |
| Builder settings | `src-tauri/src/services/webview_service.rs` | DevTools in debug builds only, hidden until hardened, new windows denied. |
