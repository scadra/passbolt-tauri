---
title: Desktop integration
sidebar_position: 7.5
---

# Desktop integration

Make Passbolt Desktop feel native: a system tray, and passkeys usable from the desktop and from
the operating system.

**Status: proposed.** Neither exists in the code today: no tray in the Tauri app on any branch,
none in the previous Windows app, and no passkey support in the desktop's interface.

## System tray

Tauri v2 ships a tray API: the `tray-icon` feature of the `tauri` crate and the `TrayIconBuilder`
in Rust. The app does not enable it yet (`src-tauri/Cargo.toml` enables `isolation` and `test`
only), so the work is integration, not new technology.

| Item | Idea | Status |
|---|---|---|
| A tray icon | Enable `tray-icon`, build the icon in `main.rs` next to the webview creation, with the app's icons from `src-tauri/icons/`. | Proposed |
| Close to tray | Closing the window hides it instead of quitting, so the session and the decrypted state survive; **Quit** in the tray menu ends the app. | Proposed |
| Tray menu | **Open Passbolt**, **Lock**, **Quit**; later the last used resources. | Proposed |
| Lock from the tray | Sends the app back to the auth mode, as a logout does today; with the [Rust worker](rust-worker.md), the worker forgets the key and the passphrase. | Proposed |
| Status | The icon shows whether the session is open or locked. | Proposed |

Keep it inside the security model:

- The menu is built and handled in Rust: no webview receives a new capability, and the isolation
  hook does not change.
- A tray action that needs the Background (lock, logout) goes through the same native topics as
  the interface, such as the logout handled by `auth_service`.
- Hiding the window keeps secrets in memory longer: pair close to tray with an inactivity lock.
