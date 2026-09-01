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

## The popup webview

`webview_service::create_tray_popup` creates it once at startup, hidden; it stays loaded across mode changes.

| Property | Value |
|---|---|
| Label | `tray-popup` (`config::TRAY_WEBVIEW_LABEL`) |
| URL | `passbolt://<TRAY_UUID>.passbolt.localhost/apps/rendered-webview/index-tray.html` (`AppMode::Tray`) |
| Origin | Its own UUID, `NavigationState::tray_uuid`, distinct from Rendered |
| Assets | The Rendered embeds: `protocol_service` serves the tray UUID as `WebviewTarget::Rendered` |
| Bundle | `dist/rendered-tray.js`, built from `apps/rendered-webview/index-tray.js` |
| Stylesheet | `ext_quickaccess.min.css` |
| CSP | The Rendered policy in `Tray` mode, see [Content Security Policy](../security/content-security-policy.md) |
| IPC | `tray-ipc-message` out, `tray-ipc-forward` in |
| Capability | `src-tauri/capabilities/tray-popup.json` |
| Window | 380 x 600 logical pixels at creation, no decorations, always on top, not in the taskbar, hidden on focus loss in release builds |
| Hardening | `webview_security::harden`, like the other two |
| Navigation guard, new window handler, page load tracking | None |

The popup is placed at the top left of the primary screen at creation: macOS binds the surface of a WKWebView to the screen it is created on.

## Topics of the tray channel

`ipc_listener_service` hands every `tray-ipc-message` to a `RenderedTopicService` with `WebviewOrigin::Tray`. The popup therefore gets exactly the rules of Rendered: the same whitelist, the same 22 reserved topics refused, the same request ID checks, and its requests are forwarded to Background. Its request IDs are registered with `WebviewOrigin::Tray`, so `handle_response_forward` sends each answer back on `tray-ipc-forward`.

One difference: only `WebviewOrigin::Rendered` may answer a prompt of Background (a passphrase request), so the popup cannot.

| Topic | Handler | Effect |
|---|---|---|
| `passbolt.tray.is-ready` | `tray_handlers::handle_tray_ready` | Sets `tray_ready`, drains `pending_messages_tray`, and sends `passbolt.background.is-ready` to the popup if Background is ready. |
| `passbolt.quickaccess.update-window-height` | `tray_handlers::handle_update_window_height` | Resizes the popup to the reported height in logical pixels, keeping its width. A height below 1 is ignored. |
| `passbolt.tray.show-main-window` | `rendered_handlers::handle_tray_show_main_window` | Shows and focuses the main window. |
| `passbolt.tray.hide-popup` | `rendered_handlers::handle_tray_hide_popup` | Hides the popup. |
| `passbolt.tabs.open-website-getting-started-page` | `handle_open_getting_started` | Opens `https://www.passbolt.com/start` in the system browser, then answers `SUCCESS`. |
| `passbolt.tabs.open-trusted-domain` | `handle_open_trusted_domain` | Shows and focuses the main window (where MFA runs), then answers `SUCCESS`. |
| `passbolt.active-tab.close` | `handle_active_tab_close` | Hides the popup, then answers `SUCCESS`. |

The three `passbolt.tabs.*` and `passbolt.active-tab.close` topics are what `ExtQuickAccess` sends in a browser to open or close tabs; they are declared in `TrayTopics` so that `AllowedTopics` accepts them. `passbolt.tray.lock-session` and `passbolt.tray.show-popup` are declared too, but have no handler and are forwarded to Background.

These handlers do not check the origin: the main Rendered webview may send them too.

## Ready handshake and storage sync

```mermaid
sequenceDiagram
    participant TR as Tray popup
    participant R as Rust
    participant BG as Background
    TR->>R: passbolt.tray.is-ready
    R->>R: tray_ready = true, drain pending_messages_tray
    alt Background already ready
        R->>TR: passbolt.background.is-ready
    end
    BG->>R: passbolt.background.is-ready
    R->>TR: passbolt.background.is-ready, if tray_ready
    BG->>R: passbolt.background.localstorage-update
    R->>TR: passbolt.rendered.localstorage-update, or buffered
```

- The popup mounts `ExtQuickAccess` only after `passbolt.background.is-ready`, so its first requests do not reach Background before Background listens.
- The popup keeps its own storage, so `handlers::buffer_or_forward_to_rendered` sends the three `localstorage` sync topics to the tray as well as to Rendered, or buffers them in `pending_messages_tray`. Other topics (vault writes, progress dialogs, session expiry) go to Rendered only.
- `reset_ready_flags` sets `tray_ready` to false on every mode change. Only `redirect_to_workspace` reloads the popup, so that `ExtQuickAccess` re-checks the sign-in and opens on its home screen.
- `require_mfa` hides the popup: MFA runs in the main window.

## Tests

No Rust test covers `tray_service`, `tray_handlers` or the tray routing: they need a running app.

## Related

- [Navigation and webviews](navigation-and-webviews.md): how the popup is created next to the other two webviews.
- [Authentication and account](auth-and-account.md): `logout`, called by **Lock**, and `redirect_to_workspace`, which reloads the popup.
- [Application state](state.md): `tray_ready`, `tray_uuid`, `pending_messages_tray`.
- [Webview isolation](../security/webview-isolation.md): the `tray-popup` capability.
