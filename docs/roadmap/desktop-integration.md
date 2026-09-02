---
title: Desktop integration
sidebar_position: 7.5
---

# Desktop integration

Make Passbolt Desktop feel native: a system tray, and passkeys usable from the desktop and from
the operating system.

**Status: in progress.** The system tray and its quick access popup came with passbolt-desktop
and are done; the items below say what they still lack. Passkeys are not started.

## System tray

The tray uses Tauri's tray API (the `tray-icon` feature of the `tauri` crate) and a third webview,
`tray-popup`, that runs `ExtQuickAccess` from `passbolt-styleguide`. See
[What came from passbolt-desktop](../desktop/what-came-from-desktop.md)
for the full list of files.

| Item | What the code does | Where | Status |
|---|---|---|---|
| A tray icon | Built at startup from the app's default window icon, tooltip "Passbolt", id `passbolt-tray`. | `src-tauri/src/services/tray_service.rs` `init`, called in `src-tauri/src/main.rs` | Done |
| Close to tray | Closing the main window hides it; on Windows, minimizing hides it too, so the OS does not suspend the process and Background's alarms keep running. | `src-tauri/src/services/webview_service.rs` `handle_rendered_window_event` | Done |
| Tray menu | **Open Passbolt**, **Lock**, **Quit**. | `tray_service::build_menu`, `handle_menu_event` | Done |
| Lock from the tray | **Lock** calls `auth_service::logout`: both webviews go back to the auth mode and the cookie jar is cleared. | `tray_service::handle_menu_event` | Done |
| Quick access popup | Left click toggles a 380 by 600 borderless popup, placed under the icon (macOS) or above it (Windows, Linux taskbar); it hides when it loses focus in release builds. Search, view, copy and create resources, and sign in, as in the browser extension's popup. | `tray_service::toggle_tray_popup`, `webview_service::create_tray_popup`, `apps/rendered-webview/index-tray.js` | Done |
| Popup IPC | Its own channels (`tray-ipc-message`, `tray-ipc-forward`), its own buffer, its own capability. | `ipc_listener_service.rs`, `src-tauri/src/services/topics/tray_handlers.rs`, `src-tauri/capabilities/tray-popup.json` | Done |
| Status | The icon does not show whether the session is open or locked. | `tray_service.rs` | Proposed |
| Inactivity lock | Hiding the window keeps the session and decrypted state in memory longer, with no lock after inactivity or when the OS session locks. | `auth_service::logout` exists; nothing triggers it on a timer or an OS event | Proposed |
| Lock clears the secrets | **Lock** keeps `CredentialCache` (the private key) and does not tell Background to forget the passphrase beyond the reload of its page. | `auth_service::logout` | Proposed |
| Unused tray topics | `passbolt.tray.show-popup` and `passbolt.tray.lock-session` are declared and whitelisted but not handled. | `src-tauri/src/topics/tray_topics.rs` | Proposed |
| Popup on the right screen | The popup is created at `(0, 0)` of the primary screen; on macOS with several screens it may stay on the primary one, because of a `tao` bug the code works around. | `webview_service::create_tray_popup`, `position_window_under_tray` | Proposed |
| Popup navigation guard | The popup has no `on_navigation` nor `on_new_window` handler. | `webview_service::create_tray_popup` | Proposed |
| Linux under GNOME | GNOME shows no tray icon without the AppIndicator extension; the app then has no visible way back once the window is closed. | `tray_service.rs` | Proposed |
| Last used resources in the menu | Not started. | `tray_service::build_menu` | Proposed |

The tray stays inside the security model:

- The menu is built and handled in Rust. **Lock** and **Open Passbolt** call Rust functions
  directly; no webview receives a new command.
- The popup is a webview like Rendered: no network, no private key, the same reserved topics
  refused by `RenderedTopicService`, and it may not answer Background's prompts.
- Its isolation hook is the same as the other webviews', with the two tray channels added.

## Passkeys

Passbolt keeps passkeys as `v5-passkey` resources (Passbolt 5.19, with the passkey resource types
enabled by an administrator). The browser extension registers and signs in with them on websites;
`passbolt-sdk` and its CLI do the same from any language, byte for byte compatible with the
extension.

The desktop is behind: it builds on `passbolt-browser-extension` 5.11.1 and `passbolt-styleguide`
5.11.3, older than passkeys. The previous Windows app has already moved to extension 5.18, with
the passkey topics: see [Lessons and gaps](../windows/lessons-and-gaps.md).

### 1. Show and manage passkeys in the workspace

| Item | Idea | Status |
|---|---|---|
| Understand the `v5-passkey` type | Today the workspace and the tray popup do not know the type. Upgrade the styleguide and the extension code to a version with passkeys, or, with the worker, handle the type in Rust through the SDK. | Proposed |
| Never show the secret | As in the SDK: the private key and PRF secrets are never displayed nor exported; only rename, URIs, description, sharing and deletion. | Proposed |
| Exports skip passkeys | CSV and KDBX exports leave passkeys out, as the SDK does. | Proposed |

### 2. Sign in with a passkey from the desktop

The desktop has no browser tab, so it cannot answer a website's `navigator.credentials` call the
way the extension does. The SDK already holds the ceremony: given the origin, the WebAuthn options
in JSON and whether the user was verified, it registers a passkey or signs with one.

| Item | Idea | Status |
|---|---|---|
| Sign with the SDK | Once the [Rust worker](rust-worker.md) runs on `passbolt-sdk`, registration and sign-in are SDK calls; the private key is decrypted in the worker, used, and dropped. | Proposed |
| User verification | The passphrase typed again, or the OS's biometrics, before each ceremony that requires it. | Proposed |

### 3. Be a passkey provider for the operating system

The most useful step: let other apps and browsers on the machine use the passkeys kept in
Passbolt, as they use those of the OS's own password manager.

| Platform | Idea | Status |
|---|---|---|
| macOS | A credential provider extension (AuthenticationServices), which macOS offers to third-party password managers for passkeys. It runs as a separate signed extension that talks to the app. | Proposed |
| Windows | The third-party passkey provider support of Windows 11, which lets a password manager answer WebAuthn requests. | Proposed |
| Linux | No system-wide passkey provider API to plug into. | Proposed |

Each provider must keep the rules of the SDK: the secret leaves the encrypted resource only in the
memory of the process that signs, never on disk and never in the OS keyring, so sharing and
unsharing in Passbolt keep their meaning.

## Related

- [What came from passbolt-desktop](../desktop/what-came-from-desktop.md)
- [Rust worker](rust-worker.md)
- [passbolt-sdk work](passbolt-sdk.md)
- [Security hardening](security-hardening.md)
- [Release and distribution](release-and-distribution.md)
