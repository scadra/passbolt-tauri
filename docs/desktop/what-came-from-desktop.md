---
title: What came from passbolt-desktop
sidebar_position: 2
---

# What came from passbolt-desktop

Find every feature this branch took from passbolt-desktop, and the files that carry it.

Each section matches one or a few commits of `backup/passbolt-desktop-83-commits`, named in the
heading tables. Where passbolt-desktop only reworded comments or reformatted code, the page says
nothing: it lists what changes how the app behaves or how you work on it.

## The tray and its quick access popup

The largest addition: a system tray icon and a third webview.

```mermaid
flowchart LR
  subgraph OS["Operating system"]
    Icon["Tray icon: passbolt-tray"]
  end
  subgraph Webviews["Three webviews"]
    R["rendered-webview: the main window"]
    T["tray-popup: ExtQuickAccess"]
    B["background-webview: hidden worker"]
  end
  Rust["Rust: three listeners, one per channel"]
  Icon -- "left click: toggle popup" --> T
  Icon -- "menu: Open, Lock, Quit" --> Rust
  R -- "rendered-ipc-message" --> Rust
  T -- "tray-ipc-message" --> Rust
  B -- "background-ipc-message" --> Rust
  Rust -- "rendered-ipc-forward" --> R
  Rust -- "tray-ipc-forward" --> T
  Rust -- "background-ipc-forward" --> B
```

| Feature | Files | Commit |
|---|---|---|
| Tray icon with the menu **Open Passbolt**, **Lock**, **Quit**; left click toggles the popup under or above the icon, on the monitor that holds it | `src-tauri/src/services/tray_service.rs` (`init`, `handle_menu_event`, `toggle_tray_popup`, `position_window_under_tray`) | `95b3947` |
| Tray created at startup, before the webviews | `src-tauri/src/main.rs` (`tray_service::init` in `setup`) | `eb5ead0` |
| The popup window: borderless, 380 by 600, always on top, hidden until the first click, hidden again when it loses focus in release builds | `src-tauri/src/services/webview_service.rs` (`create_tray_popup`, `handle_tray_popup_window_event`) | `e890a32` |
| Close to tray, and minimize to tray on Windows | `webview_service.rs` (`handle_rendered_window_event`) | `e890a32` |
| The popup's page: `ExtQuickAccess` mounted with `detached={true}`, a fix for the create flow (`ResourceViewPage.loadResource` retried on the next `storage` event) | `apps/rendered-webview/index-tray.js`, bundle `rendered-tray` in `apps/rendered-webview/webpack.config.js` | `986200f`, `05c0dfd` |
| Its own origin, `index-tray.html`, CSP and stylesheet (`ext_quickaccess.min.css`) | `src-tauri/src/services/protocol_service.rs`, `local_folder_service.rs` (`AppMode::Tray`), `src-tauri/src/models/app_mode.rs` | `8e966b9`, `3d6f0c9` |
| Its capability: events on its own window, opener scoped to `help.passbolt.com` and `www.passbolt.com` | `src-tauri/capabilities/tray-popup.json` | `cea4509` |
| Readiness and buffer: `passbolt.tray.is-ready` drains `pending_messages_tray`; `passbolt.quickaccess.update-window-height` resizes the window | `src-tauri/src/services/topics/tray_handlers.rs` | `95b3947` |
| Tray topics, and the browser-tab topics `ExtQuickAccess` emits, answered by Rust | `src-tauri/src/topics/tray_topics.rs`, `quickaccess_topics.rs`, `apps/rendered-webview/src/topics/trayTopics.js`, `rendered_handlers.rs` (`handle_open_getting_started`, `handle_open_trusted_domain`, `handle_active_tab_close`) | `30ec819`, `9125dd0`, `21bde4c` |
| Background answers the popup: `passbolt.auth.check-status`, `passbolt.auth.logout` and `passbolt.auth.is-mfa-required` in auth mode; stubs for `passbolt.sso.get-local-configured-provider` and `passbolt.quickaccess.prepare-resource` | `apps/background-webview/src/events/authEvents.js`, `main-auth.js`, `main-workspace.js` | `6897cb2`, `581e815` |
| Tauri features `tray-icon`, `image-png`, `image-ico` | `src-tauri/Cargo.toml` | `daae634` |

`passbolt.tray.show-popup` and `passbolt.tray.lock-session` are declared but nothing sends or
handles them yet: the menu's **Lock** calls `auth_service::logout` directly.

## IPC: three channels, one listener each

| Feature | Files | Commit |
|---|---|---|
| One global listener per channel, registered once at setup: `rendered-ipc-message`, `tray-ipc-message`, `background-ipc-message`. The channel tells Rust which webview sent the message. | `src-tauri/src/services/ipc_listener_service.rs` (`register_listeners`) | `4fcec42` |
| Requests tagged with their origin, `WebviewOrigin::Rendered` or `WebviewOrigin::Tray`, so a Background response goes back to the webview that asked | `src-tauri/src/state/ipc_state.rs`, `services/topics/handlers.rs` (`forward_to_origin`, `forward_to_tray`) | `0a2f59b`, `21bde4c` |
| One `RenderedTopicService` for Rendered and the tray, with tray-only routes | `src-tauri/src/services/rendered_topic_service.rs` | `dfe73f5` |
| Storage updates sent to both Rendered and the tray, buffered per webview | `handlers.rs` (`buffer_or_forward_to_rendered`, `is_localstorage_sync_topic`) | `21bde4c` |
| Emits run on the async runtime (`tauri::async_runtime::spawn`), with debug-only timing traces | `handlers.rs` | `21bde4c` |
| The isolation hook allows the two tray channels | `src/isolation/index.js` | `627877b` |
| New topics in the whitelist: `passbolt.auth.check-status`, `passbolt.auth.is-mfa-required`, `passbolt.metadata-key.trust-confirm`, `passbolt.addon.is-configured`, the SSO, remember-me, quick access and tray topics | `src-tauri/src/topics/*.rs`, `models/messaging.rs` | `30ec819` |

## WebView2 hardening on Windows

| Setting turned off | Interface |
|---|---|
| Default context menus, default script dialogs, zoom control, status bar, host objects, devtools | `ICoreWebView2Settings` |
| Browser accelerator keys | `ICoreWebView2Settings3` |
| General autofill, password autosave | `ICoreWebView2Settings4` |
| Pinch zoom | `ICoreWebView2Settings5` |
| Swipe navigation | `ICoreWebView2Settings6` |

`src-tauri/src/services/webview_security.rs` (`apply_windows_settings`), with the `webview2-com`
crate added to `src-tauri/Cargo.toml` (`9d2a219`, `daae634`). It runs on all three webviews. When
an interface is missing on an old WebView2 runtime, the settings it holds are skipped with a debug
log. Linux (`apply_linux_settings`) still only logs.
