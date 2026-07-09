---
title: Rendered to Background
sidebar_position: 5
---

# Rendered to Background

This page follows a message from the UI through `RenderedTopicService`: the checks it passes, the topics Rust handles itself, and the forward to Background.

## Where it enters

`register_rendered_listener` (`src-tauri/src/services/ipc_listener_service.rs`) is called by `webview_service::create_webviews` on the Rendered window, right after it is built and hardened. It listens on `rendered-ipc-message` with `webview.listen`, parses the payload with `parse_ipc_payload`, and calls `RenderedTopicService::handle`.

`RenderedTopicService` is created once per listener with `RenderedTopicService::default()`, which builds its `AllowedTopics` whitelist: the whitelist is computed once at startup, not per message.
