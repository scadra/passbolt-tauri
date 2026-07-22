---
title: Navigation and webviews
sidebar_position: 7
---

# Navigation and webviews

This page documents how the two webviews are created (`webview_service`), hardened (`webview_security`), wired to IPC (`ipc_listener_service`) and kept on their own origin (`navigation_service`).

## webview_service

`src-tauri/src/services/webview_service.rs`.

### create_webviews

Create both webviews for the boot mode.

```rust
pub fn create_webviews(
    app: &AppHandle,
    mode: &AppMode,
    rendered_uuid: &str,
    background_uuid: &str,
) -> Result<(), tauri::Error>
```

Called once from the `setup` hook in `src-tauri/src/main.rs`, inside `tauri::async_runtime::spawn`. A failure is logged with `[Setup] Failed to create webviews`.

| Setting | Rendered | Background |
|---|---|---|
| Label | `rendered-webview` | `background-webview` |
| Title | `Passbolt` | `Passbolt Background` |
| Size | 1024 x 768 | default |
| Visible | created hidden, shown after hardening | always hidden, `skip_taskbar(true)` |
| DevTools | `devtools(cfg!(debug_assertions))`, opened automatically in debug | same |
| `use_https_scheme` | true on Windows only | same |
| `on_navigation` | `navigation_service::rendered_navigation_starting` | `navigation_service::background_navigation_starting` |
| `on_new_window` | `navigation_service::handle_new_window_requested`, then `NewWindowResponse::Deny` | `NewWindowResponse::Deny` |
| `on_page_load` Started / Finished | `set_rendered_page_loaded(false / true)`, plus MFA completion check on Finished | `set_background_page_loaded(false / true)` |
| After build | `webview_security::harden`, `ipc_listener_service::register_rendered_listener`, `show()` | `webview_security::harden`, `ipc_listener_service::register_background_listener` |

The initial URL is `WebviewUrl::CustomProtocol(passbolt://...)` on macOS and Linux, and `WebviewUrl::External(https://passbolt....)` on Windows, built with `config::to_navigation_url`.

The page-loaded flags matter to IPC: `handlers::forward_to_rendered` buffers and `forward_to_background` drops a message while the target page is loading.

### build_webview_url

```rust
pub fn build_webview_url(webview_dir: &str, uuid: &str, mode: &AppMode) -> String
```

Returns `passbolt://UUID.passbolt.localhost/apps/WEBVIEW_DIR/index-MODE.html`, where `MODE` is `import`, `auth` or `workspace`.

```text
passbolt://3f2c1a9e-0000-4000-8000-000000000001.passbolt.localhost/apps/rendered-webview/index-auth.html
```

### build_origin

```rust
pub fn build_origin(uuid: &str) -> String
```

Returns `config::browser_origin(uuid)`: `passbolt://UUID.passbolt.localhost/` on macOS and Linux, `https://passbolt.UUID.passbolt.localhost/` on Windows. The navigation guards compare URLs against it.
