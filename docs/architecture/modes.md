---
title: Modes
sidebar_position: 5
---

# Modes

This page describes the three modes of the application, the bundles each one loads, and how the application moves from one to another.

## The three modes

`AppMode` (`src-tauri/src/state/app_mode.rs`) has three values. The current one is kept in `NavigationState.current_mode`.

| Mode | Purpose | Rendered app | Background main | Stylesheet |
|---|---|---|---|---|
| `Import` | First launch: import an account kit | `AppImport` | `MainImport` (`src/main-import.js`) | `ext_authentication.min.css` |
| `Auth` | Sign in with the passphrase, then MFA | `AppAuthentication` | `MainAuth` (`src/main-auth.js`) | `ext_authentication.min.css` |
| `Workspace` | The password workspace | `AppWorkspace` | `MainWorkspace` (`src/main-workspace.js`) | `ext_app.min.css` |

A mode is a pair of pages. Each webview loads its own `index-MODE.html`:

| Mode | Rendered page and bundle | Background page and bundle |
|---|---|---|
| Import | `apps/rendered-webview/index-import.html`, `dist/rendered-import.js` | `apps/background-webview/index-import.html`, `dist/background-import.js` |
| Auth | `apps/rendered-webview/index-auth.html`, `dist/rendered-auth.js` | `apps/background-webview/index-auth.html`, `dist/background-auth.js` |
| Workspace | `apps/rendered-webview/index-workspace.html`, `dist/rendered-workspace.js` | `apps/background-webview/index-workspace.html`, `dist/background-workspace.js` |

The HTML pages do not exist on disk: `ProtocolService` generates them, and the mode comes from the requested file name (`parse_index_mode()`), not from the state. See [The passbolt:// protocol](protocol-and-content-serving.md).

## What each Background main does

| Main | On start | Registers |
|---|---|---|
| `MainImport` | Clears `localStorage` | `AuthImportEvents` (`passbolt.background.verify-account-kit`, `passbolt.auth-import.verify-passphrase`, `passbolt.auth-import.import-account`), `PownedPasswordEvents` |
| `MainAuth` | Waits for `passbolt.account.set-current`, clears `localStorage` except the `resourceGridUserSetting-*` keys, runs `DesktopSetAccountController` | `AuthEvents`, `ConfigEvents`, `LocaleEvents`, `DesktopEvents`, `OrganizationSettingsEvents` |
| `MainWorkspace` | Listens for the account kit at once, initialises storage and `Config`, checks the account (`ensureWorkspaceAccount`), republishes `_passbolt_data` | 34 event groups from the extension and the desktop, then sends `passbolt.background.is-ready`, starts the session check loop, `KeepSessionAliveService` and the alarms |
