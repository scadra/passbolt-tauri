---
title: Lessons and remaining gaps
sidebar_position: 12
---

# Lessons and remaining gaps

Take away what the port from the Windows app teaches, and the list of what is still to bring over from it.

## What the port teaches

- **The two-webview split was the right base.** Keeping the key and the network out of the visible webview carried over unchanged to three engines. Tauri even tightened it: Background lost its own network access.
- **Reuse beats rewrite for the JavaScript.** 42 of the Background files are byte-identical to the Windows ones, and most of the others differ by a few lines. The integration with the browser extension, its polyfills and controllers came for free.
- **Platform features hide in the native layer.** Much of the Windows app's protection was WebView2 itself: `WebResourceRequested`, `IsWebMessageEnabled`, the sender of a web message, seven settings, the UWP sandbox, clipboard flags. None of them exists in Tauri's cross-platform API, and each needs an explicit replacement or a per-OS implementation.
- **Trust the sender explicitly.** The Windows app got the sender from WebView2. Tauri events have none, so the port added reserved topics and split request IDs, and the security review now points at the event layer itself.
- **Storage is a design choice, not a detail.** Moving from on-disk `localStorage` to memory removed data at rest but added a sync protocol with its own ordering problems (debounce, flush before responses, buffering, recovery of `_passbolt_data`).
- **A fork drifts.** The Windows app kept aligning with each extension release (5.14 to 5.18) after the fork. Without a shared code base, every alignment has to be done twice.

## Remaining gaps

Ordered by impact. Each comes from the comparison pages of this section.

| # | Gap | Windows reference | Where in Tauri | Kind |
|---|---|---|---|---|
| 1 | WebView2 settings: password autosave, host objects, script dialogs, context menus, accelerator keys, swipe | `MainController.SetWebviewSettings` | `services/webview_security.rs` `apply_windows_settings` | Security |
| 2 | Sender authentication of IPC messages | `WebMessageReceived` sender + `IsVirtualHost` | `ipc_listener_service`, isolation hook | Security, to confirm |
| 3 | Clipboard kept out of history and cloud sync | `ClipboardContentOptions` in `BackgroundTopic` | `clipboard_service.rs` (`arboard` `SetExtWindows::exclude_from_history`) | Security |
| 4 | Extension 5.12 to 5.18: 18 topics, passkeys, WebAuthn MFA setup, site settings, legacy user settings | `Topics/*.cs`, `main-workspace.js` | `topics/*.rs`, `apps/background-webview` | Feature |
| 5 | Desktop controllers for theme, locale, security token and site settings | `Webviews/Background/src/controllers/*DesktopController.js` | `apps/background-webview/src/controllers` | Feature |
| 6 | Session-expired dialog and workspace gate | `Webviews/Rendered/src/components/HandleSessionExpired.js`, `WorkspaceGate.js` | `apps/rendered-webview/src/components` | Feature |
| 7 | Duo MFA navigation and resources | `MfaService` Duo regex, `HttpService.isDuoAllowed` | `mfa_service.rs`, `navigation_service.rs`, CSP | Feature |
| 8 | `Passkeys.configuration` Deny rule | `RbacService.AddDesktopRbac` | `rbac_service.rs` | Feature |
| 9 | Per-context resource filter (media, websocket) | `HttpService.IsResourceAllowed` | CSP in `local_folder_service.rs` | Defence in depth |
| 10 | Binary HTTP bodies and error format | `SendResponseToWebview` streams, `SendErrorToWebview` | `http_fetch_service.rs` | Compatibility |
| 11 | Packaging: product name, identifier, MSIX or Store, signing, architectures | `Package.appxmanifest`, `passbolt-windows.csproj` | `tauri.conf.json` | Release |
| 12 | Crash dialog | `App_UnhandledException` | `main.rs` | Usability |
| 13 | Migration path for Windows app users | Credential Locker entries with the Windows user name | `keyring_service.rs` | Product decision: today, users import the account kit again |

The security items are tracked with more detail in [Security](../security/README.md); the roadmap orders the work.

## Next steps

- [Roadmap](../roadmap/README.md): security hardening, release and distribution, the Rust worker.
- [What improved, what regressed](improvements-and-regressions.md)
- [Security of Passbolt Desktop](../security/README.md)
