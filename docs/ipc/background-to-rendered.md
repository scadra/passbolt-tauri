---
title: Background to Rendered
sidebar_position: 6
---

# Background to Rendered

This page lists what Rust does with each message from Background: the natively handled topics, the events it relays to the UI, and the responses it forwards.

## Where it enters

`register_background_listener` (`src-tauri/src/services/ipc_listener_service.rs`) listens on `background-ipc-message` on the Background window and calls `BackgroundTopicService::handle` (`src-tauri/src/services/background_topic_service.rs`).

Unlike `RenderedTopicService`, `BackgroundTopicService` has no whitelist: it is a `match` on the topic. A topic it does not match is accepted only if it is a UUID, as a response. Everything else is dropped with `Unknown non-UUID topic, dropping`.

```mermaid
flowchart TD
  A["message from Background"] --> B{"topic matched by an arm?"}
  B -- "yes" --> C["native handler"]
  B -- "no" --> D{"is_valid_uuid topic?"}
  D -- "no" --> E["drop: Unknown non-UUID topic"]
  D -- "yes" --> F["handle_response_forward"]
  F --> G{"claim_response topic?"}
  G -- "None" --> H["drop: Response to an unknown request"]
  G -- "Some" --> I{"original topic is passbolt.rbacs.find-me?"}
  I -- "yes" --> J["inject_desktop_denies"] --> K["forward_to_rendered"]
  I -- "no" --> K
```
