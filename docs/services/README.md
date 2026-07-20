---
title: Rust services
sidebar_position: 1
---

# Rust services

This section is a module-by-module reference of the Rust backend in `src-tauri/src/`: what each service does, its public functions, the topics that trigger it, the state it touches and its tests.

The IPC routing itself (listeners, topic whitelist, request IDs, buffering) is described in [IPC](../ipc/README.md). The threat model and the reasons behind each check are in [Security](../security/README.md).

## How the backend is laid out

`src-tauri/src/services/mod.rs` groups the services in four layers.

| Layer | Modules | Role |
|---|---|---|
| Topic routing | `rendered_topic_service`, `background_topic_service`, `topics/handlers`, `topics/background_handlers`, `topics/rendered_handlers` | Receive an `IpcMessage`, pick a handler, forward to the other webview. |
| Domain services | `auth_service`, `account_service`, `settings_service`, `mfa_service`, `rbac_service`, `http_fetch_service`, `cookie_service`, `clipboard_service`, `download_service`, `asset_service` | Do the work a topic asks for. |
| Infrastructure | `webview_service`, `ipc_listener_service`, `protocol_service`, `local_folder_service`, `navigation_service`, `keyring_service` | Create the webviews, serve `passbolt://`, guard navigation, store credentials. |
| Platform utilities | `webview_security`, `url_validation`, `key_validation` | Harden webviews, compare origins, read OpenPGP key packets. |

Next to `services/`, the crate has `models/` (wire and storage structs), `state/` (the shared `AppState`), `topics/` (33 `define_topics!` modules), `config.rs` (constants and platform URL helpers) and `error.rs` (`AppError`).

```mermaid
flowchart LR
    RV["Rendered webview"] -- "rendered-ipc-message" --> RL["ipc_listener_service"]
    BG["Background webview"] -- "background-ipc-message" --> BL["ipc_listener_service"]
    RL --> RTS["RenderedTopicService"]
    BL --> BTS["BackgroundTopicService"]
    RTS --> RH["rendered_handlers"]
    BTS --> BH["background_handlers"]
    RH --> D1["asset_service / navigation_service"]
    BH --> D2["auth / account / settings / http_fetch / cookie / clipboard / download / rbac"]
    D2 --> KR["keyring_service"]
    D2 --> ST["AppState"]
    RH --> ST
```
