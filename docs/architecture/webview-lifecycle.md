---
title: Webview lifecycle and navigation
sidebar_position: 7
---

# Webview lifecycle and navigation

This page describes how Rust creates the three webviews and the system tray, tracks the loading of
each page, guards navigation, keeps the app alive when its window closes, and delivers messages only
when a page can receive them.

## Creation

`main.rs` spawns one task that calls `webview_service::create_webviews()` (Rendered, then
Background) and then `webview_service::create_tray_popup()`. Each builds a `WebviewWindow` with
`tauri::WebviewWindowBuilder`: no window is declared in `tauri.conf.json`.

| Setting | Rendered | Background | Tray popup |
|---|---|---|---|
| Label | `rendered-webview` | `background-webview` | `tray-popup` |
| URL | `index-MODE.html` on its UUID | `index-MODE.html` on its UUID | `index-tray.html` on its UUID |
| URL type | `utils::url::to_webview_url`: `WebviewUrl::CustomProtocol`, or `WebviewUrl::External` on Windows | same | same |
| `use_https_scheme` | `true` on Windows only | same | same |
| Title | `Passbolt` | `Passbolt Background` | `Passbolt Quick Access` |
| Size | `inner_size(1024.0, 768.0)` | default | `inner_size(380.0, 600.0)`, not resizable, no decorations |
| `visible` | `false`, then `show()` after hardening | `false`, never shown | `false`, shown by the tray icon |
| `skip_taskbar` | no | `true` | `true`, plus `always_on_top(true)` |
| `devtools` | `cfg!(debug_assertions)`, opened at start in debug | same | same |
| `on_navigation` | `navigation_service::rendered_navigation_starting` | `navigation_service::background_navigation_starting` | none |
| `on_new_window` | `handle_new_window_requested`, then `Deny` | `Deny` | none |
| `on_page_load` | page-loaded flag, MFA completion check | page-loaded flag | none |
| Window events | close and minimize hide the window, see [Close and hide](#close-and-hide) | none | hide on blur, release builds only |

Each window is created hidden and hardened by `webview_security::harden()`, which runs the platform
settings inside `with_webview()`:

| Platform | What `harden()` does |
|---|---|
| macOS | `setAllowsBackForwardNavigationGestures(false)`, `setAllowsMagnification(false)`, `setAllowsLinkPreview(false)`, and the native context menu removed by replacing `menuForEvent:` and `willOpenMenu:withEvent:` on `WKContentView`. |
| Windows | Through `webview2-com`: default context menus, script dialogs, zoom control, status bar, host objects and DevTools off; then, when the WebView2 runtime supports them, browser accelerator keys (`ICoreWebView2Settings3`), general autofill and password autosave (`Settings4`), pinch zoom (`Settings5`) and swipe navigation (`Settings6`) off. |
| Linux | Logs `Linux WebKitGTK hardening not yet implemented` at debug level. |

A hardening failure is logged and the webview is used anyway. On Windows, `SetAreDevToolsEnabled(false)`
applies in debug builds too, so the DevTools that `webview_service` opens may not be available there.
See the [security section](../security/README.md) for the rationale.

## IPC listeners

`ipc_listener_service::register_listeners()` runs once, from `setup` in `main.rs`, before the
webviews exist. It registers one `app.listen()` per channel:

| Listener | Event | Router |
|---|---|---|
| `register_rendered_listener` | `rendered-ipc-message` | `RenderedTopicService::handle` with `WebviewOrigin::Rendered` |
| `register_tray_listener` | `tray-ipc-message` | `RenderedTopicService::handle` with `WebviewOrigin::Tray` |
| `register_background_listener` | `background-ipc-message` | `BackgroundTopicService::handle` |

The event name tells Rust which webview a message comes from: each webview emits on its own channel,
and each channel has exactly one listener. A JS `emit()` broadcasts to every listener of an event
name, so the earlier design, one `webview.listen()` per webview on a shared name, ran each handler
once per webview. `parse_ipc_payload()` ignores an empty or `null` payload. A payload that is not an
`IpcMessage` is logged with an `error!` that includes it. The tray listener logs the size of each
payload, not its content.

Rust answers with `app.emit_to(label, event, &ipc)` on `rendered-ipc-forward`,
`tray-ipc-forward` or `background-ipc-forward`, from a task spawned on `tauri::async_runtime`.
A response goes back to the webview that asked: `IpcState::claim_response` returns the
`WebviewOrigin` registered with the request ID, and `handlers::forward_to_origin` picks the channel.

## Readiness flags

Two kinds of flags, both in `NavigationState`, decide whether Rust may emit to a webview:

| Flag | Set to true | Set to false | Means |
|---|---|---|---|
| `rendered_page_loaded`, `background_page_loaded` | `on_page_load` `Finished` | `on_page_load` `Started`, `reset_ready_flags()` | The page finished loading; on macOS, `evaluateJavaScript` is safe. |
| `rendered_ready`, `background_ready` | `handle_rendered_ready`, `handle_background_ready` | `reset_ready_flags()` | The JS application mounted its listeners. |
| `tray_ready` | `handle_tray_ready` | `reset_ready_flags()` | The popup listens on `tray-ipc-forward`. |

The forwarding helpers of `src-tauri/src/services/topics/handlers.rs` use them:

| Helper | Check | If the check fails |
|---|---|---|
| `forward_to_rendered()` | `rendered_page_loaded` | The message is pushed to `IpcState.pending_messages`. |
| `forward_to_background()` | `background_page_loaded` | The message is dropped with `[IPC] Background page not loaded, dropping`. |
| `forward_to_tray()` | none | Always emitted. |
| `buffer_or_forward_to_rendered()` | `background_ready`, then `forward_to_rendered()` | The message is pushed to `pending_messages`. It renames `passbolt.background.localstorage-*` topics to their Rendered names, and copies those storage topics to the popup: forwarded when `tray_ready`, otherwise pushed to `pending_messages_tray`. |

`handle_rendered_ready()` drains `pending_messages` and `handle_tray_ready()` drains
`pending_messages_tray`, each in order. A mode switch empties both buffers with
`reset_for_navigation()`.

```mermaid
flowchart LR
  M["message for Rendered"] --> A{"via buffer_or_forward?"}
  A -- yes --> B{"background_ready?"}
  B -- no --> P[("pending_messages")]
  B -- yes --> C{"rendered_page_loaded?"}
  A -- no --> C
  C -- no --> P
  C -- yes --> E["emit_to rendered-ipc-forward"]
  R["passbolt.rendered.is-ready"] --> D["drain pending_messages"]
  P --> D
  D --> C
```

:::caution
Background has no buffer. A message Rust sends to Background while its page loads is lost, which is
why the account kit is sent only after `passbolt.background.listener-ready`, and the passphrase only
after `passbolt.background.is-ready`.
:::

## Close and hide

Closing the main window does not quit the app. `handle_rendered_window_event` handles the window
events of Rendered:

| Event | Platform | Effect |
|---|---|---|
| `WindowEvent::CloseRequested` | all | `api.prevent_close()`, then `window.hide()`. |
| `WindowEvent::Resized` while `is_minimized()` | Windows only | `window.hide()`. |

On Windows, a minimized window lets the OS suspend the process after a few seconds, which would stop
Background; hiding it keeps the process active. The window comes back from the tray menu
(**Open Passbolt**) or the popup (`passbolt.tray.show-main-window`). The Background window and the
popup stay alive the whole run.

## The system tray

`tray_service::init()` runs in `setup`, before the IPC listeners and the webviews. It builds the
tray icon (`TRAY_ID` `passbolt-tray`) from the default window icon, with the tooltip `Passbolt`
and a menu. A failure is logged as `[Setup] Tray init failed` (`AppError::TrayInit`) and the app
starts without a tray. It needs the `tray-icon` feature of `tauri` (see
[Tauri configuration](tauri-configuration.md)).

| Menu item | Id | Effect |
|---|---|---|
| **Open Passbolt** | `tray_open` | `show_main_window()`: unminimizes, shows and focuses Rendered. |
| **Lock** | `tray_lock` | `auth_service::logout()`: navigates Rendered and Background to auth mode and clears the cookie jar. Background does not call the server's logout, and the popup is not reloaded. |
| **Quit** | `tray_quit` | `app.exit(0)`. This is the way to end the process. |

`show_menu_on_left_click(false)`: the menu opens with a right click. A left click toggles the
quick access popup with `toggle_tray_popup()`. See [Tray popup webview](../webviews/tray-webview.md).

## Navigation

`handlers::navigate_webview(app, label, url)` converts the URL with `config::to_navigation_url()`,
finds the window by label and calls `window.navigate()`. It logs `[NAV] LABEL → URL`, and a warning
if the webview does not exist or the navigation fails.

### Rendered guard

`rendered_navigation_starting()` returns `true` to allow a navigation:

1. A URL on Rendered's own origin is allowed.
2. Otherwise, the URL is allowed only while `mfa_active` is true and `mfa_service::is_mfa_url()`
   accepts it: same origin as the trusted domain, and a path starting with `/mfa/verify/` or equal
   to `/`.
3. A refused URL whose path ends with `/auth/login` means the session expired on the server: the
   guard calls `auth_service::handle_session_expiry()`, which calls `logout()`.
4. During MFA, a URL for which `mfa_service::has_mfa_completed()` is true (the root of the trusted
   domain) calls `auth_service::handle_mfa_completed()` and is blocked, so the MFA page stays until
   the workspace is ready.

`on_page_load` `Finished` also checks `has_mfa_completed()` while MFA is active, as a second path to
the same handler (`handle_mfa_completed_from_page_load()`).

### Background guard

`background_navigation_starting()` allows only Background's own origin and logs every other URL as
`Background blocked`.

### Tray popup

The popup has no navigation guard and no new-window handler. Rust navigates it only from
`auth_service::redirect_to_workspace()`, to its own `index-tray.html`.

### New windows

Rendered and Background deny every new window. For Rendered, `handle_new_window_requested()` first
opens the URL in the system browser with the opener plugin if it starts with
`https://help.passbolt.com/` or `https://www.passbolt.com/`, or equals
`https://en.wikipedia.org/wiki/Phishing`. The JS `externalLinkPolyfill` handles `window.open()`
before it reaches Rust; this handler mostly catches `target="_blank"` links.

## Related

- [Startup sequence](startup-sequence.md)
- [Modes](modes.md)
- [Application state](application-state.md)
- [Tray popup webview](../webviews/tray-webview.md)
- [IPC](../ipc/README.md)
- [Security](../security/README.md)
