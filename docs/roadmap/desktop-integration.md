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
| Understand the `v5-passkey` type | Today the workspace does not know the type. Upgrade the styleguide and the extension code to a version with passkeys, or, with the worker, handle the type in Rust through the SDK. | Proposed |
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

- [Rust worker](rust-worker.md)
- [passbolt-sdk work](passbolt-sdk.md)
- [Security hardening](security-hardening.md)
- [Release and distribution](release-and-distribution.md)
