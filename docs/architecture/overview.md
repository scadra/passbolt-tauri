---
title: Overview
sidebar_position: 2
---

# Overview

This page explains how Passbolt Desktop is built: one Rust process, two isolated webviews, and a topic-based message bus between them.

## The dual-webview model

Passbolt Desktop reuses the code of the Passbolt browser extension. In a browser, the extension has a visible part (the pages and the popup, built with `passbolt-styleguide`) and a hidden part (the background page, which holds the private key and calls the API). The desktop application keeps the same split and turns each part into a webview:

| Webview | Label | Visible | Runs | Can reach |
|---|---|---|---|---|
| Rendered | `rendered-webview` | Yes, a 1024 x 768 window titled `Passbolt` | React UI from `passbolt-styleguide` (`apps/rendered-webview`) | Its own `passbolt://` origin, the Tauri IPC, images of the trusted domain |
| Background | `background-webview` | Never, `skip_taskbar(true)` | `passbolt-browser-extension` and OpenPGP.js behind WebExtension polyfills (`apps/background-webview`) | Its own `passbolt://` origin and the Tauri IPC only |

Neither webview talks to the other: every message goes through Rust. Neither may `fetch` the Passbolt server either: every API request of the Background webview is proxied by Rust (`passbolt.http.fetch`, see `src-tauri/src/services/http_fetch_service.rs`). Rendered only loads images of the trusted domain, and shows the server's own MFA page during an MFA sign-in.
