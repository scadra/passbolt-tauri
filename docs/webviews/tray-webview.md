---
title: Tray popup webview
sidebar_position: 8.5
---

# Tray popup webview

This page describes the third webview: the quick access popup that opens from the system tray
icon, how it boots, what it may send and receive, and how it follows the modes of the app.

The popup runs `ExtQuickAccess`, the quick access React app of `passbolt-styleguide` (the popup
of the browser extension): sign in, home with suggestions, search, browse by filter, view a
resource and create one. Like Rendered, it is a pure view: every action is a topic Background
answers, through Rust. It came with the code of passbolt-desktop, together with the
[system tray](../architecture/webview-lifecycle.md#the-system-tray).

## The window

`webview_service::create_tray_popup()` builds the popup once at startup, right after the other two
webviews, from the task spawned in `main.rs`. It is never destroyed: the tray icon shows and
hides it.

| Setting | Value |
|---|---|
| Label | `tray-popup` (`config::TRAY_WEBVIEW_LABEL`) |
| URL | `passbolt://<TRAY_UUID>.passbolt.localhost/apps/rendered-webview/index-tray.html` (`https://passbolt.<TRAY_UUID>...` on Windows), from `build_webview_url("rendered-webview", uuid, &AppMode::Tray)` |
| Origin | Its own UUID, `NavigationState.tray_uuid`, distinct from the Rendered one |
| Title | `Passbolt Quick Access` |
| Size | `inner_size(380.0, 600.0)`, not resizable. 380 px matches `.quickaccess { width: 38rem }` of the styleguide CSS. |
| Window | `decorations(false)`, `skip_taskbar(true)`, `always_on_top(true)`, `visible(false)`, `focused(false)`, created at `position(0.0, 0.0)` |
| DevTools | `devtools(cfg!(debug_assertions))`, opened at creation in debug builds |
| Hardening | `webview_security::harden()`, as the other two |
| Handlers | No `on_navigation`, `on_new_window` or `on_page_load` |

`handle_tray_popup_window_event` hides the popup when it loses focus (`WindowEvent::Focused(false)`),
in release builds only, so that the DevTools do not close it while you debug.

### Show, place and size

A left click on the tray icon (`MouseButtonState::Up`) calls `tray_service::toggle_tray_popup()`:
it hides the popup if it is visible, otherwise it places it and shows and focuses it.

`position_window_under_tray()` places the popup on the monitor of the click:

- On macOS the click position is local to its screen, so it picks the smallest monitor whose width
  still contains `click.x` ("smallest fit").
- The popup is centred on the click, `POPUP_GAP_PX` (10 px) below it when the click is in the top
  half of the monitor (macOS menu bar), above it otherwise (Windows or Linux taskbar).
- It is clamped inside the monitor with a margin of `POPUP_EDGE_MARGIN_PX` (10 px).

:::note
A comment of `create_tray_popup` says the popup is not positioned near the click because of a
`tao` bug on macOS with several screens. The code of `tray_service.rs` does call `set_position` on
every show; the comment predates it.
:::

The height follows the content. A `ResizeObserver` of the styleguide (`ManageQuickAccessMode`)
sends `passbolt.quickaccess.update-window-height` with the height of the body;
`tray_handlers::handle_update_window_height()` keeps the width and calls `set_size` with a
`LogicalSize`. A height below 1 is ignored.
