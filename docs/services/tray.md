---
title: System tray
sidebar_position: 7.5
---

# System tray

This page documents the system tray: the icon and its menu (`tray_service`), the quick access popup webview, and the topics it handles in Rust (`tray_handlers` and parts of `rendered_handlers`).

The tray keeps the process alive while the main window is hidden, and gives a quick access popup that runs the `ExtQuickAccess` app of `passbolt-styleguide`, the same one as the browser extension popup.

## tray_service

`src-tauri/src/services/tray_service.rs`.

### init

```rust
pub fn init(app: &AppHandle) -> Result<(), AppError>
```

Called from the `setup` hook of `main.rs`, before the webviews are created. A failure is logged (`[Setup] Tray init failed`) and the app starts without a tray.

- Builds the icon `passbolt-tray` (`TRAY_ID`) from `app.default_window_icon()`, with the tooltip `Passbolt`. A missing icon gives `AppError::TrayInit("default window icon missing")`.
- Attaches the menu, shown on right click only (`show_menu_on_left_click(false)`).
- Routes menu clicks to `handle_menu_event` and icon events to `handle_tray_event`.

### The menu

| Item | ID | Action |
|---|---|---|
| **Open Passbolt** | `tray_open` | `show_main_window`: unminimize, show and focus `rendered-webview`. |
| **Lock** | `tray_lock` | `auth_service::logout`: both main webviews go to auth mode and the cookie jar is cleared. |
| **Quit** | `tray_quit` | `app.exit(0)`, the only way to quit: closing the main window only hides it. |

**Lock** sends nothing to the server and does not reload the tray popup.

### Left click: toggle the popup

`handle_tray_event` reacts to `TrayIconEvent::Click` with the left button released, and calls `toggle_tray_popup`:

- If the popup is visible, it is hidden.
- Otherwise `position_window_under_tray` places it, then it is shown and focused.

`position_window_under_tray` picks the monitor of the icon with a "smallest fit" rule (on macOS the click position is local to its screen), centres the popup on the click, puts it below the icon when the click is in the top half of the screen (macOS menu bar) and above it otherwise (Windows and Linux taskbars), with a gap of `POPUP_GAP_PX` (10), then clamps it inside the monitor with a margin of `POPUP_EDGE_MARGIN_PX` (10).
