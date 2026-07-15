---
title: Background webview
sidebar_position: 3
---

# Background webview

This page describes the hidden webview: its three entry points, the order in which it installs its polyfills, and how each mode boots and signs the user in.

## Layout of `apps/background-webview`

| Path | Content |
|---|---|
| `index-import.js`, `index-auth.js`, `index-workspace.js` | Entry points, one per mode. |
| `src/main-import.js`, `src/main-auth.js`, `src/main-workspace.js` | `MainImport`, `MainAuth`, `MainWorkspace`: register the topic listeners of the mode. |
| `src/polyfill/` | The `chrome.*` and `window.fetch` shims. See [Background polyfills](background-polyfills.md). |
| `src/shared/IPCHandler.js` | The port: emit, listen and request over Tauri events. See [JavaScript IPC client](ipc-client.md). |
| `src/events/` | 17 desktop event modules that bind topics to controllers. |
| `src/controllers/` | 13 desktop controllers that replace or wrap extension controllers. |
| `src/services/` | Desktop services: login, account kit check, export, workspace account, alarms. |
| `src/entity/AuthImportEntity/` | `AuthImportEntity`, the validated account kit plus its passphrase. |
| `src/enumerations/appEventEnumeration.js` | The topic constants the desktop code emits. |
| `src/models/`, `src/data/` | `CurrentUser`, `PassboltData`, `Settings` models (unused by the runtime code), and account fixtures for tests. |
| `test/` | Jest setup. See [Testing](testing.md). |
