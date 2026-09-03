---
title: Navigation and webviews
sidebar_position: 7
---

# Navigation and webviews

This page documents how the webviews are created (`webview_service`), hardened (`webview_security`), wired to IPC (`ipc_listener_service`) and kept on their own origin (`navigation_service`).

The third webview, the tray popup, is created by the same service; its specifics are in [System tray](tray.md).

## webview_service

`src-tauri/src/services/webview_service.rs`.

### create_webviews and create_tray_popup

```rust
pub fn create_webviews(
    app: &AppHandle,
    mode: &AppMode,
    rendered_uuid: &str,
    background_uuid: &str,
) -> Result<(), tauri::Error>

pub fn create_tray_popup(app: &AppHandle, uuid: &str) -> Result<(), tauri::Error>
```

The `setup` hook of `src-tauri/src/main.rs` calls both, one after the other, inside `tauri::async_runtime::spawn`. A failure is logged with `[Setup] Failed to create webviews` or `[Setup] Failed to create tray popup`.

| Setting | Rendered | Background | Tray popup |
|---|---|---|---|
| Label | `rendered-webview` | `background-webview` | `tray-popup` |
| Title | `Passbolt` | `Passbolt Background` | `Passbolt Quick Access` |
| Size | 1024 x 768 | default | 380 x 600, then resized by the popup |
| Visible | built hidden, shown after hardening | always hidden, `skip_taskbar(true)` | hidden until a tray click; `decorations(false)`, `always_on_top(true)`, `skip_taskbar(true)`, `resizable(false)` |
| DevTools | `devtools(cfg!(debug_assertions))`, opened automatically in debug | same | same |
| `use_https_scheme` | true on Windows only | same | same |
| URL | `index-MODE.html` of `rendered-webview` | `index-MODE.html` of `background-webview` | `index-tray.html` of `rendered-webview`, on its own UUID |
| `on_navigation` | `navigation_service::rendered_navigation_starting` | `navigation_service::background_navigation_starting` | none |
| `on_new_window` | `navigation_service::handle_new_window_requested`, then `NewWindowResponse::Deny` | `NewWindowResponse::Deny` | none |
| `on_page_load` Started / Finished | `set_rendered_page_loaded(false / true)`, plus `check_mfa_completion` on Finished | `set_background_page_loaded(false / true)` | none |
| Window events | `handle_rendered_window_event` | none | `handle_tray_popup_window_event` |
| After build | `webview_security::harden`, then `show()` | `webview_security::harden` | `webview_security::harden` |

The initial URL comes from `utils::url::to_webview_url`: `WebviewUrl::CustomProtocol(passbolt://...)` on macOS and Linux, `WebviewUrl::External(https://passbolt....)` on Windows, built with `config::to_navigation_url`.

The page-loaded flags matter to IPC: `handlers::forward_to_rendered` buffers and `forward_to_background` drops a message while the target page is loading. `forward_to_tray` emits at once.

### Window events

| Function | Event | Effect |
|---|---|---|
| `handle_rendered_window_event` | `CloseRequested` | `api.prevent_close()`, then `window.hide()`: closing the main window hides it in the tray, the app keeps running. |
| `handle_rendered_window_event` | `Resized` while minimized, Windows only | `window.hide()`. A minimized window lets Windows suspend the process; a hidden one does not. |
| `handle_tray_popup_window_event` | `Focused(false)`, release builds only | `window.hide()`: the popup closes when it loses focus. Debug builds keep it open for the DevTools. |

The app quits only from the **Quit** item of the tray menu (`app.exit(0)`).

### build_webview_url

```rust
pub fn build_webview_url(webview_dir: &str, uuid: &str, mode: &AppMode) -> String
```

Returns `passbolt://UUID.passbolt.localhost/apps/WEBVIEW_DIR/index-MODE.html`, where `MODE` is `import`, `auth`, `workspace` or `tray`.

```text
passbolt://3f2c1a9e-0000-4000-8000-000000000001.passbolt.localhost/apps/rendered-webview/index-auth.html
```

### build_origin

```rust
pub fn build_origin(uuid: &str) -> String
```

Returns `config::browser_origin(uuid)`: `passbolt://UUID.passbolt.localhost/` on macOS and Linux, `https://passbolt.UUID.passbolt.localhost/` on Windows. The navigation guards compare URLs against it.

## navigation_service

`src-tauri/src/services/navigation_service.rs` mirrors the C# `MainController` navigation handlers of the former Windows app.

### navigate_both_webviews

```rust
pub fn navigate_both_webviews(app: &AppHandle, state: &AppState, mode: AppMode)
```

Clears the cookie jar when `mode` is `AppMode::Auth`, calls `state.reset_for_navigation()` (ready flags, page-loaded flags, `mfa_active`, both message buffers), sets the mode, and navigates Background then Rendered to their `index-MODE.html` with `handlers::navigate_webview`. The tray popup is not navigated. Used by `auth_service::redirect_to_auth` and `navigate_to_current_mode`.

### navigate_to_current_mode

```rust
pub fn navigate_to_current_mode(app: &AppHandle, state: &AppState)
```

Triggered by `passbolt.tab.reload` (the retry button of the unexpected-error screen, or **Sign in** after a session expiry). It navigates to `index-MODE.html` rather than reloading, because React Router paths such as `/app/passwords` are not real assets.

### rendered_navigation_starting

```rust
pub fn rendered_navigation_starting(app: &AppHandle, url: &tauri::Url) -> bool
```

```mermaid
flowchart TD
    A["Rendered wants to navigate to URL"] --> B{"URL starts with Rendered origin?"}
    B -- yes --> OK["allow"]
    B -- no --> C{"mfa_active and is_mfa_url?"}
    C -- no --> D{"path ends with /auth/login?"}
    D -- yes --> L["auth_service::handle_session_expiry"] --> NO["block"]
    D -- no --> NO
    C -- yes --> E{"mfa_active and has_mfa_completed?"}
    E -- yes --> M["auth_service::handle_mfa_completed"] --> NO
    E -- no --> OK
```

The `/auth/login` branch handles session expiry: the server redirects there, the guard blocks it and logs out.

### background_navigation_starting

```rust
pub fn background_navigation_starting(app: &AppHandle, url: &tauri::Url) -> bool
```

Allows only URLs starting with the Background origin. Everything else is blocked and logged as a warning: the private key lives in this webview.

### handle_new_window_requested

```rust
pub fn handle_new_window_requested(app: &AppHandle, url: &str)
```

Opens the URL in the system browser with `tauri_plugin_opener` when it is allowlisted; blocks it otherwise. The webview's own new window is always denied.

| List | Match | Entries |
|---|---|---|
| `ALLOWED_EXTERNAL_PREFIXES` | prefix on the raw string | `https://help.passbolt.com/`, `https://www.passbolt.com/` |
| `ALLOWED_EXTERNAL_EXACT` | exact | `https://en.wikipedia.org/wiki/Phishing` |

The same three URLs are the `opener:allow-open-url` scope of `src-tauri/capabilities/rendered-webview.json`. The JavaScript `externalLinkPolyfill` handles `window.open()` and link clicks first; this handler mostly catches what it misses.

### handle_mfa_completed_from_page_load

```rust
pub fn handle_mfa_completed_from_page_load(app: &AppHandle, _state: &AppState)
```

Called by `webview_service::check_mfa_completion` when a page of the trusted domain root finishes loading during MFA. It calls `auth_service::handle_mfa_completed`. See [MFA](mfa.md).

### handlers::navigate_webview

`src-tauri/src/services/topics/handlers.rs` holds the helper every service navigates with:

```rust
pub fn navigate_webview(app: &AppHandle, label: &str, url: &str)
```

It converts the URL with `config::to_navigation_url` (a no-op except on Windows), parses it with `.unwrap()`, and calls `window.navigate`. A missing webview or a navigation error is logged as a warning.

## webview_security

`src-tauri/src/services/webview_security.rs`.

```rust
pub fn harden(window: &WebviewWindow) -> Result<(), String>
```

Runs platform code through `window.with_webview` between `build()` and `show()`, for all three webviews. An error is logged by the caller; the webview is still shown.

| Platform | What `harden` does |
|---|---|
| macOS (WKWebView) | `setAllowsBackForwardNavigationGestures(false)`, `setAllowsMagnification(false)`, `setAllowsLinkPreview(false)`, and `disable_wkcontent_view_context_menu`: replaces `menuForEvent:` (returns nil) and `willOpenMenu:withEvent:` (no-op) on the private `WKContentView` class with `class_replaceMethod`, once per process (`std::sync::Once`). |
| Windows (WebView2) | `apply_windows_settings`, through `webview2-com`, on `CoreWebView2().Settings()`: see the table below. |
| Linux (WebKitGTK) | Nothing (`apply_linux_settings` logs "not yet implemented"). |

| WebView2 interface | Setting, all set to `false` |
|---|---|
| `ICoreWebView2Settings` | `SetAreDefaultContextMenusEnabled`, `SetAreDefaultScriptDialogsEnabled`, `SetIsZoomControlEnabled`, `SetIsStatusBarEnabled`, `SetAreHostObjectsAllowed`, `SetAreDevToolsEnabled` |
| `ICoreWebView2Settings3` | `SetAreBrowserAcceleratorKeysEnabled` |
| `ICoreWebView2Settings4` | `SetIsGeneralAutofillEnabled`, `SetIsPasswordAutosaveEnabled` |
| `ICoreWebView2Settings5` | `SetIsPinchZoomEnabled` |
| `ICoreWebView2Settings6` | `SetIsSwipeNavigationEnabled` |

When the controller or its settings cannot be read, the whole step is skipped with a warning. When a newer interface (3 to 6) is missing from the installed runtime, its settings are skipped with a debug line. The return value of each setter is ignored. `SetAreDevToolsEnabled(false)` is applied in every build, so the DevTools that debug builds open are turned off on Windows.

## ipc_listener_service

`src-tauri/src/services/ipc_listener_service.rs`.

| Function | Description |
|---|---|
| `register_listeners(app: &AppHandle)` | Called once from `setup`. Registers the three listeners below with `app.listen()`. |
| `register_rendered_listener` (private) | `rendered-ipc-message` into `RenderedTopicService::handle(..., WebviewOrigin::Rendered)`. |
| `register_tray_listener` (private) | `tray-ipc-message` into another `RenderedTopicService::handle(..., WebviewOrigin::Tray)`. Logs the payload size, then the topic, `requestId` and status, never the payload. |
| `register_background_listener` (private) | `background-ipc-message` into `BackgroundTopicService::handle`. |
| `parse_ipc_payload(payload: &str) -> Option<Result<IpcMessage, serde_json::Error>>` | `None` for an empty or `null` payload, otherwise the `serde_json` parse result. |

Each channel has exactly one Rust listener. The listeners used to be registered per webview, and a JavaScript `emit()` reached every one of them: a request ran twice and the second sign-in POST got a 409. With one listener per channel name, the channel tells Rust which webview the message is for; Tauri does not tell it which webview sent it (see [Known limitations](../security/known-limitations.md)).

A parse error is logged at error level with the raw payload.

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/services/webview_service.rs` | 8 tests on `build_webview_url`: each webview and mode, the `passbolt` scheme, UUID and domain in the URL. No test covers the `tray` mode. |
| `src-tauri/tests/services/navigation_service.rs` | 9 tests on the MFA allowlist through `AppState` and `mfa_service`, plus `auth_login_path_detected_as_session_expiry` and `mfa_url_not_detected_as_session_expiry`. |
| `src-tauri/tests/services/ipc_listener_service.rs` | 7 tests on `parse_ipc_payload`: valid, minimal and full payloads, empty string, missing `topic`, invalid JSON, JSON array. |

`create_webviews`, `create_tray_popup`, `harden`, the window events and the guards themselves need a running Tauri app and have no automated test.

## Related

- [MFA](mfa.md): the external navigation the Rendered guard allows.
- [System tray](tray.md): the tray icon and the popup webview.
- [Protocol and local folder](protocol-and-local-folder.md): what the `passbolt://` URLs serve.
- [Architecture](../architecture/README.md): why the webviews have separate origins.
- [IPC](../ipc/README.md): what happens after the listeners.
