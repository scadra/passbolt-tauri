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

## Entry points

The three `index-*.js` files are identical except for the main class they import. Each one imports the polyfills in a fixed order, then runs `new Main()`.

```js title="apps/background-webview/index-workspace.js"
import './src/polyfill/browserPolyfill';
import './src/polyfill/browserSecurityPolyfill';
import "./src/polyfill/commandPolyfill"
import './src/polyfill/desktopPolyfill';
import './src/polyfill/storagePolyfill';
import './src/polyfill/runtimePolyfill';
import './src/polyfill/alarmPolyfill';
import './src/polyfill/cookiePolyfill';
import './src/polyfill/scriptingPolyfill';
import './src/polyfill/sessionStoragePolyfill';
import './src/polyfill/fetchPolyfill';
import Main from "./src/main-workspace";

new Main();
```

The order matters:

- `browserPolyfill` creates `window.chrome` and aliases `global.browser` to it, so every later polyfill and the extension code see the same object.
- `storagePolyfill` creates `window.chrome.storage`, which `sessionStoragePolyfill` then extends with `storage.session`.
- `cookiePolyfill` and `fetchPolyfill` call `IPCHandler.getInstance()`, which creates the singleton port and starts listening on `background-ipc-forward` before the main class runs.

ES module imports are hoisted and run in order, so all polyfills are in place before the extension modules imported by `main-*.js` evaluate.

## The worker and its port

The extension code expects a `worker` object with a `port` that has `on`, `once`, `emit` and `request`, as in the browser extension. Each main class builds it the same way:

```js
this.worker = {port: IPCHandler.getInstance()};
```

Every event module then registers listeners with `worker.port.on(topic, handler)`. A handler receives the `requestId` first, then the arguments, and answers with `worker.port.emit(requestId, 'SUCCESS', result)` or `worker.port.emit(requestId, 'ERROR', error)`.
