---
title: Topic catalog
sidebar_position: 10
---

# Topic catalog

This page lists every topic string the Rust side knows, grouped by module, with what Rust does with it.

## How to read the tables

- The 33 module sections hold the 137 entries declared with `define_topics!` in `src-tauri/src/topics/`. The last section holds the 21 native constants of `src-tauri/src/config.rs`. Together they make the 155 distinct topics of the `AllowedTopics` whitelist.
- **Forwarded to Background** means: when Rendered sends it, Rust checks it against the whitelist, registers its `requestId`, and forwards it unchanged. Background answers with the request ID as topic.
- **Reserved** means Rendered may not send it (`is_allowed_from_rendered` refuses it). See [Rendered to Background](rendered-to-background.md).
- **From Background** describes what `BackgroundTopicService` does when Background sends it. A topic with no such note is dropped when Background sends it without being a response. See [Background to Rendered](background-to-rendered.md).
- A topic is only useful if a listener exists for it in Background (the extension or `apps/background-webview/src/events/`) or in Rendered. The catalog lists what Rust allows, not what each mode listens to: the import and auth modes register far fewer listeners than the workspace.
