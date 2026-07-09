---
title: Buffering and the ready handshake
sidebar_position: 7
---

# Buffering and the ready handshake

This page explains how Rust avoids sending messages to a webview that cannot receive them: the four readiness flags, the message buffer for Rendered, and the handshake that tells each webview the other one is up.

## Why it is needed

Both webviews load asynchronously and reload on every mode change (import, auth, workspace). Background starts writing its storage, and therefore sending `passbolt.background.localstorage-update`, before the React app of Rendered has registered its listeners. A message emitted to a page that is loading is lost, and on macOS an emit into a WKWebView that is navigating can block the main thread.

## The four flags

They live in `NavigationState` (`src-tauri/src/state/navigation_state.rs`), each in its own `Mutex<bool>`.

| Flag | Set to `true` | Set to `false` | Means |
|---|---|---|---|
| `rendered_page_loaded` | `on_page_load` `Finished` of Rendered (`webview_service.rs`) | `on_page_load` `Started`, `reset_ready_flags` | The Rendered page is loaded; emitting into it is safe. |
| `background_page_loaded` | `on_page_load` `Finished` of Background | `on_page_load` `Started`, `reset_ready_flags` | Same for Background. |
| `rendered_ready` | `handle_rendered_ready` | `reset_ready_flags` | The React app has mounted and listens. |
| `background_ready` | `handle_background_ready` | `reset_ready_flags` | Background has its account and its listeners. |

`AppState::reset_for_navigation` calls `navigation.reset_ready_flags()` (which also clears `mfa_active`) and `ipc.clear_pending_messages()`. It runs before every navigation of both webviews: `navigate_both_webviews`, `redirect_to_workspace`, `rollback_import`.
