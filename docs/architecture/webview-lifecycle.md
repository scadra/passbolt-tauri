---
title: Webview lifecycle and navigation
sidebar_position: 7
---

# Webview lifecycle and navigation

This page describes how Rust creates the two webviews, tracks their loading, guards their navigation, and delivers messages only when a page can receive them.

## Creation

`webview_service::create_webviews()` creates two `WebviewWindow`s with `tauri::WebviewWindowBuilder`. No window is declared in `tauri.conf.json`: both are built in code.

| Setting | Rendered | Background |
|---|---|---|
| Label | `rendered-webview` (`config::RENDERED_WEBVIEW_LABEL`) | `background-webview` (`config::BACKGROUND_WEBVIEW_LABEL`) |
| URL | `WebviewUrl::CustomProtocol`, or `WebviewUrl::External` on Windows | same |
| `use_https_scheme` | `true` on Windows only | same |
| Title | `Passbolt` | `Passbolt Background` |
| Size | `inner_size(1024.0, 768.0)` | default |
| `visible` | `false`, then `show()` after hardening | `false`, never shown |
| `skip_taskbar` | no | `true` |
| `devtools` | debug builds only, opened at start | debug builds only, opened at start |
| `on_navigation` | `navigation_service::rendered_navigation_starting` | `navigation_service::background_navigation_starting` |
| `on_new_window` | `handle_new_window_requested`, then `Deny` | `Deny` |
| `on_page_load` | page-loaded flag, MFA completion check | page-loaded flag |

Each window is created hidden, hardened by `webview_security::harden()`, and given its IPC listener before it can show anything. `harden()` runs the platform settings inside `with_webview()`:

| Platform | What `harden()` does |
|---|---|
| macOS | Disables back/forward swipe gestures, pinch-to-zoom, link preview, and the native context menu (by replacing `menuForEvent:` and `willOpenMenu:withEvent:` on `WKContentView`). |
| Windows | Logs `Windows WebView2 hardening not yet implemented`. |
| Linux | Logs `Linux WebKitGTK hardening not yet implemented`. |

A hardening failure is logged and the webview is used anyway. See the [security section](../security/README.md) for the rationale.

## IPC listeners

`ipc_listener_service` registers one listener per webview with `webview.listen()`, not `app.listen()`:

| Listener | Event | Router |
|---|---|---|
| `register_rendered_listener` | `rendered-ipc-message` emitted by the Rendered webview | `RenderedTopicService::handle` |
| `register_background_listener` | `background-ipc-message` emitted by the Background webview | `BackgroundTopicService::handle` |

A listener only gets events emitted by its own webview, so Rendered cannot pass for Background. `parse_ipc_payload()` ignores an empty or `null` payload and logs a payload that is not an `IpcMessage`.

Rust answers with `app.emit_to(label, event, &ipc)` on `rendered-ipc-forward` or `background-ipc-forward`, from a task spawned on `tauri::async_runtime`.

## Readiness flags

Two kinds of flags, both in `NavigationState`, decide whether Rust may emit to a webview:

| Flag | Set to true | Set to false | Means |
|---|---|---|---|
| `rendered_page_loaded`, `background_page_loaded` | `on_page_load` `Finished` | `on_page_load` `Started`, `reset_ready_flags()` | The page finished loading; on macOS, `evaluateJavaScript` is safe. |
| `rendered_ready`, `background_ready` | `handle_rendered_ready`, `handle_background_ready` | `reset_ready_flags()` | The JS application mounted its listeners. |

The forwarding helpers of `src-tauri/src/services/topics/handlers.rs` use them:

| Helper | Check | If the check fails |
|---|---|---|
| `forward_to_rendered()` | `rendered_page_loaded` | The message is pushed to `IpcState.pending_messages`. |
| `forward_to_background()` | `background_page_loaded` | The message is dropped with `[IPC] Background page not loaded, dropping`. |
| `buffer_or_forward_to_rendered()` | `background_ready`, then `forward_to_rendered()` | The message is pushed to `pending_messages`. It also renames `passbolt.background.localstorage-*` topics to their Rendered names. |

`handle_rendered_ready()` drains `pending_messages` and forwards each message in order. A mode switch empties the buffer with `reset_for_navigation()`.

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
Background has no buffer. A message Rust sends to Background while its page loads is lost, which is why the account kit is sent only after `passbolt.background.listener-ready`, and the passphrase only after `passbolt.background.is-ready`.
:::

## Navigation

`handlers::navigate_webview(app, label, url)` converts the URL with `config::to_navigation_url()`, finds the window by label and calls `window.navigate()`. It logs `[NAV] LABEL → URL`, and a warning if the webview does not exist or the navigation fails.

### Rendered guard

`rendered_navigation_starting()` returns `true` to allow a navigation:

1. A URL on Rendered's own origin is allowed.
2. Otherwise, the URL is allowed only while `mfa_active` is true and `mfa_service::is_mfa_url()` accepts it: same origin as the trusted domain, and a path starting with `/mfa/verify/` or equal to `/`.
3. A refused URL whose path ends with `/auth/login` means the session expired on the server: the guard calls `auth_service::logout()`.
4. During MFA, a URL for which `mfa_service::has_mfa_completed()` is true (the root of the trusted domain) calls `handle_mfa_completed_from_page_load()` and is blocked, so the MFA page stays until the workspace is ready.

`on_page_load` `Finished` also checks `has_mfa_completed()` while MFA is active, as a second path to the same handler.

### Background guard

`background_navigation_starting()` allows only Background's own origin and logs every other URL as `Background blocked`.

### New windows

Both webviews deny every new window. For Rendered, `handle_new_window_requested()` first opens the URL in the system browser with the opener plugin if it starts with `https://help.passbolt.com/` or `https://www.passbolt.com/`, or equals `https://en.wikipedia.org/wiki/Phishing`. The JS `externalLinkPolyfill` handles `window.open()` before it reaches Rust; this handler mostly catches `target="_blank"` links.

## Related

- [Startup sequence](startup-sequence.md)
- [Modes](modes.md)
- [Application state](application-state.md)
- [IPC](../ipc/README.md)
- [Security](../security/README.md)
