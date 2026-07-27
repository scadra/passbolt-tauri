---
title: passbolt:// protocol hardening
sidebar_position: 5
---

# passbolt:// protocol hardening

Learn how the custom `passbolt://` scheme serves both webviews from the binary, and which checks every request passes.

## Why a custom protocol

Both webviews load everything from `passbolt://`, served by `ProtocolService` (`src-tauri/src/services/protocol_service.rs`). `main.rs` registers it with `register_asynchronous_uri_scheme_protocol(config::PROTOCOL_SCHEME, ...)`. Nothing is read from the disk at run time: the assets are compiled into the binary with `rust-embed`.

| Embed | Folder | Served to |
|---|---|---|
| `RenderedDistAssets` | `apps/rendered-webview/dist` | Rendered |
| `RenderedSrcAssets` | `apps/rendered-webview/src` | Rendered only, under `src/` |
| `RenderedImgAssets` | `apps/rendered-webview/img` | Rendered only, under `img/` |
| `BackgroundDistAssets` | `apps/background-webview/dist` | Background |
