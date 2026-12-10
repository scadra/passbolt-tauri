---
title: Porting map
sidebar_position: 11
---

# Porting map

Find, for every class of the Windows app, the Rust module or JavaScript file that took over its job in Passbolt Desktop.

Windows paths are relative to `passbolt-windows/passbolt/`, Tauri paths to this repository. "None" means the job is gone or not ported; the last column says which.

## Application and controller

| Windows | Job | Tauri | Notes |
|---|---|---|---|
| `App.xaml.cs` `App.OnLaunched` | Entry point, local folder init, frame | `src-tauri/src/main.rs` `main()` | No folder to prepare: index pages are generated in memory. |
| `App.xaml.cs` `App_UnhandledException` | Crash dialog | None | Not ported; release builds abort on panic. |
| `MainPage.xaml`, `MainPage.xaml.cs` | Two `WebView2` controls, event wiring | `services/webview_service.rs` `create_webviews` | Two windows instead of one page. |
| `Controllers/MainController.cs` `LoadWebviews` | Start the webviews, set sources, subscribe events | `webview_service::create_webviews`, `ipc_listener_service` | |
| `MainController.BackgroundNavigationStarting` | Mode choice from the Credential Locker, trusted domain | `main.rs` `determine_initial_mode`, `state/navigation_state.rs` | |
| `MainController.SetWebviewSettings` | WebView2 hardening | `services/webview_security.rs` `harden` | macOS done; Windows and Linux only log. |
| `MainController.NewWindowRequested` | Block windows, open allowed links | `on_new_window` in `webview_service`, `navigation_service::handle_new_window_requested` | |
| `MainController.AllowNavigation`, `RenderedNavigationStarting` | Navigation guard, session expiry, MFA completion, `IsWebMessageEnabled` | `navigation_service::rendered_navigation_starting`, `background_navigation_starting` | `IsWebMessageEnabled` has no equivalent. |
| `MainController.AllowFrameNavigation` | Iframe guard (never subscribed) | CSP `default-src 'none'` and `frame-src` | |
| `MainController.WebResourceRequested` | Resource filter and HTTP proxy | `services/http_fetch_service.rs` via `passbolt.http.fetch`; CSP for the rest | Per-context filter not ported. |
| `MainController.WebMessageReceived` | Sender check, UUID and topic validation, dispatch | `ipc_listener_service`, `RenderedTopicService::handle`, `BackgroundTopicService::handle` | |
| `MainController.BackgroundNavigationCompleted` | Send `passbolt.account.set-current` | `auth_service::send_account_kit` on `passbolt.background.listener-ready` | Sent when the listener exists. |
