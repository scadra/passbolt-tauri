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

## State and Rust services

| Feature | Files | Commit |
|---|---|---|
| Poison-free `Mutex` and `RwLock` wrappers: a panic while a lock is held no longer breaks every later access | `src-tauri/src/utils/sync.rs` | `0c3c8c0` |
| State on `RwLock` where reads dominate; the credential cache under one lock so `clear` is atomic | `src-tauri/src/state/*.rs`, `credential_cache.rs` | `0a2f59b` |
| Tray state: its UUID, `tray_ready`, `pending_messages_tray` | `navigation_state.rs`, `ipc_state.rs`, `app_state.rs` (`reset_for_navigation` clears both buffers) | `0a2f59b` |
| `IndexContext` and `WebviewTarget` models for the index page and CSP | `src-tauri/src/models/index_context.rs`, `webview_target.rs` | `3d6f0c9` |
| `to_webview_url`: the right `WebviewUrl` per platform | `src-tauri/src/utils/url.rs` | `0c3c8c0` |
| The cookie jar is cleared when the app enters the auth mode | `src-tauri/src/services/navigation_service.rs` (`navigate_both_webviews`) | `e890a32` |
| The parsing of clipboard, download and cookie requests moved into their services (`write_from_ipc`, `download_from_ipc`, `handle_get_cookie_ipc`) | `clipboard_service.rs`, `download_service.rs`, `cookie_service.rs` | `d8da607`, `01c3acf` |
| MFA cookies injected with `SameSite=Lax`, with names (never values) logged at `info` | `cookie_service.rs` (`inject_cookies_into_webview`) | `01c3acf` |
| A debug service: `trace_debug` and `trace_page_lock`, silent in release | `src-tauri/src/services/debug_service.rs` | `f24f0b5` |
| `AppError::TrayInit` | `src-tauri/src/error.rs` | `7728957` |
| Tauri feature `devtools` | `src-tauri/Cargo.toml` | `daae634` |

## JavaScript apps

| Feature | Files | Commit |
|---|---|---|
| A `Logger` in both webviews, silent when `NODE_ENV` is `production` | `apps/*/src/shared/Logger.js` | `a24bcdd`, `617e61b` |
| The Rendered `IPCHandler` takes its channel names as options (`forwardEvent`, `messageEvent`, `debugLabel`) and exposes a `ready` promise, so the tray popup reuses it on `tray-ipc-*` | `apps/rendered-webview/src/shared/IPCHandler.js` | `617e61b` |
| Polyfills reworked: browser security, external links, fetch | `apps/*/src/polyfill/` | `3b50a99`, `b7200e0` |
| The workspace and auth apps of passbolt-desktop | `apps/rendered-webview/src/AppWorkspace.js`, `AppAuthentication.js`, `src/js/Stylesheet.js` | `46ed4f6` |
| `AccountEvents` and `RememberMeEvents` listened in auth mode | `apps/background-webview/src/main-auth.js` | `581e815` |
| Tests: a Tauri mock for Jest (`window.__TAURI_INTERNALS__`), tests of the IPC handlers, polyfills, storage, `RenderedWebview`, `ResourcesWebviewContext`, `AppAuthentication` and several controllers | `apps/background-webview/test/polyfill/tauriPolyfill.js`, `apps/*/src/**/*.test.js` | `88a7ef8`, `211e9c0`, `4b1029e`, `b7200e0`, `617e61b`, `34205df`, `46ed4f6` |

## Tests, CI and tooling

| Feature | Files | Commit |
|---|---|---|
| Rust tests for models, state, services and `utils::sync`: 294 tests in all | `src-tauri/tests/` | `f71c70e` |
| GitLab pipeline: lint, tests with coverage, SonarQube, audits, secret detection, webview build | `.gitlab-ci.yml`, `sonar-project.properties` | `a8e6933` |
| GitHub workflow for SonarQube | `.github/workflows/sonarqube.yml` | `a8e6933` |
| Pre-push hook: ESLint and lockfile-lint in both apps, `cargo clippy -D warnings` | `.husky/pre-push`, `prepare` script in `package.json` | `a8e6933`, `b5ef025` |
| Scripts `tauri:dev` (`RUST_LOG=warn,passbolt=info`), `tauri:dev:debug`, `tauri:dev:release`, `account:delete:macos` | `package.json` | `b5ef025` |
| Remove the Gatekeeper quarantine of an unsigned macOS build | `scripts/unquarantine-macos.command` | `edcf05d` |
| A dev container | `.devcontainer/` | `fc31209` |
| Claude Code rules (`no-await-while-holding-lock`, `no-magic-ipc-topics`, `no-unwrap-in-services`, `prefer-rwlock`, `thiserror-not-anyhow`, `use-logger-not-console`) and skills (`add-ipc-topic`, `add-rust-service`, `webview-controller-test`) | `.claude/rules/`, `.claude/skills/` | `74f9e90` |
| Feature notes and plans | `tauri/` (an Obsidian vault: architecture, features, security), `plans/` | `b0412b0`, `4839ddd` |

:::note
The notes in `tauri/` describe passbolt-desktop as its authors wrote them. Where they disagree
with the code, the code wins: for example `tauri/features/14 - System Tray.md` is the best
description of the tray, but this branch adds the fixes of [Fixes kept on top](fixes-kept-on-top.md).
:::

## Related

- [Fixes kept on top](fixes-kept-on-top.md)
- [Desktop integration](../roadmap/desktop-integration.md): what the tray still lacks.
- [Security hardening](../roadmap/security-hardening.md)
