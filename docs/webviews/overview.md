---
title: What runs where
sidebar_position: 2
---

# What runs where

This page maps the JavaScript of Passbolt Desktop: which code runs in which webview, in which mode, and what each side may and may not do.

## Two apps, three webviews

The repository holds two independent npm projects under `apps/`. Each one builds its own bundles, has its own `package.json`, `node_modules`, webpack and Jest configuration. The Rendered project runs in two webviews: the main window and the tray popup.

| | Rendered webview | Tray popup | Background webview |
|---|---|---|---|
| Folder | `apps/rendered-webview` | `apps/rendered-webview` (`index-tray.js`) | `apps/background-webview` |
| Tauri label | `rendered-webview` | `tray-popup` | `background-webview` |
| Window | Visible, titled **Passbolt**, 1024 x 768; closing it hides it | Hidden until a click on the tray icon; 380 px wide, borderless, always on top | Always hidden, `skip_taskbar(true)` |
| What it runs | React 17 applications built from `passbolt-styleguide` components | `ExtQuickAccess`, the quick access app of `passbolt-styleguide` | `passbolt-browser-extension` controllers, models and services, with OpenPGP.js |
| Package version | `2.0.1` | same project | `2.1.0` |
| Main dependencies | `react@17.0.2`, `react-dom@17.0.2`, `react-router-dom@^5.2.0`, `react-i18next@^11.8.5`, `passbolt-styleguide@^5.11.3`, `@tauri-apps/api@^2.6.0`, `@tauri-apps/plugin-opener@^2.4.0` | same | `passbolt-browser-extension@5.11.1` (pinned), `openpgp@^6.1.1`, `passbolt-styleguide@^5.11.3`, `@tauri-apps/api@^2.6.0`, `buffer`, `stream-browserify`, `validator`, `formdata-node` |
| IPC channels | `rendered-ipc-message`, `rendered-ipc-forward` | `tray-ipc-message`, `tray-ipc-forward` | `background-ipc-message`, `background-ipc-forward` |
| Talks to the Passbolt API | Never: its CSP has no HTTPS `connect-src` | Never | Only through Rust: `window.fetch` is replaced by an IPC proxy |
| Holds the private key | Never | Never | Yes, in the extension's `Keyring` and `_passbolt_data` |
| Tauri capability | `src-tauri/capabilities/rendered-webview.json`: events plus `opener:allow-open-url` for three URL patterns | `src-tauri/capabilities/tray-popup.json`: events plus `opener:allow-open-url` for two URL patterns | `src-tauri/capabilities/background-webview.json`: events only |

The Rendered webview and the tray popup are pure views. Every action the user takes becomes a topic sent to Background, through Rust. Background does the work with the browser extension code and answers.

```mermaid
flowchart LR
  subgraph RV["Rendered webview"]
    APP["AppImport / AppAuthentication / AppWorkspace"]
    RIPC["IPCHandler, rendered side"]
    WS["WebviewStorage + renderedStore"]
  end
  subgraph TP["Tray popup webview"]
    QA["ExtQuickAccess"]
    TIPC["IPCHandler, tray channels"]
  end
  subgraph Rust["Rust core"]
    R["topic routing, fetch proxy, keyring"]
  end
  subgraph BG["Background webview"]
    BIPC["IPCHandler, background side"]
    MAIN["MainImport / MainAuth / MainWorkspace"]
    EXT["passbolt-browser-extension events and controllers"]
    POLY["chrome.* polyfills"]
  end
  API[("Passbolt API")]
  APP --> RIPC
  RIPC -- "rendered-ipc-message" --> R
  R -- "background-ipc-forward" --> BIPC
  BIPC --> MAIN --> EXT
  EXT --> POLY
  POLY -- "background-ipc-message: passbolt.http.fetch, localstorage-update" --> R
  R -- "reqwest" --> API
  R -- "rendered-ipc-forward" --> RIPC
  QA --> TIPC
  TIPC -- "tray-ipc-message" --> R
  R -- "tray-ipc-forward: responses, localstorage-update" --> TIPC
  RIPC --> WS
```

## Three modes, seven bundles

The app has three modes. Rust decides the first one at startup in `src-tauri/src/main.rs`: `Auth` when the OS keyring holds an account, `Import` otherwise. Each mode loads its own pair of bundles in Rendered and Background. The tray popup loads `rendered-tray.js` once, whatever the mode, and only mounts its app when Background is ready (auth or workspace). See [Tray popup webview](tray-webview.md).

| Mode | When | Rendered bundle and root component | Background bundle and main class |
|---|---|---|---|
| Import | No account stored yet | `rendered-import.js`, `AppImport` | `background-import.js`, `MainImport` |
| Auth | Sign in with the passphrase | `rendered-auth.js`, `AppAuthentication` | `background-auth.js`, `MainAuth` |
| Workspace | After sign in, and after MFA | `rendered-workspace.js`, `AppWorkspace` | `background-workspace.js`, `MainWorkspace` |

A mode change is a full page navigation of Rendered and Background to another `index-MODE.html`. Nothing in JavaScript memory survives it, except what was written to `sessionStorage` (see [storage sync](storage-sync.md)). The popup is reloaded only on the switch to the workspace.

## How a page is loaded

Rust serves every page and asset through the `passbolt://` protocol. Each webview has its own random UUID host, so each one is a separate origin.

1. Rust navigates the webview to `passbolt://UUID.passbolt.localhost/apps/WEBVIEW/index-MODE.html` (`apps/rendered-webview/index-tray.html` for the popup). On Windows the browser-visible form is `https://passbolt.UUID.passbolt.localhost/...`.
2. `ProtocolService` generates the HTML in memory, with a per-mode Content Security Policy as an HTTP header and as a meta tag.
3. The HTML loads one script, `dist/rendered-MODE.js`, `dist/rendered-tray.js` or `dist/background-MODE.js`. Rendered and the popup also get `src/js/Stylesheet.js`, which picks the CSS theme.
4. The bundle installs its polyfills, opens its IPC listener and starts the app for the mode.

The generated HTML has no `div` for React: the Rendered entry point creates its own container. The Tauri isolation iframe (`#__tauri_isolation__`) is styled to zero size.

```html title="index-workspace.html, Rendered (generated by local_folder_service.rs)"
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; ..." />
    <meta name="instance-uuid" content="UUID" />
    <style>#__tauri_isolation__ { width: 0 !important; height: 0 !important; ... }</style>
    <script id="stylesheet-manager" data-file="ext_app.min.css"
            src="passbolt://UUID.passbolt.localhost/apps/rendered-webview/src/js/Stylesheet.js"></script>
</head>
<body>
    <script src="passbolt://UUID.passbolt.localhost/apps/rendered-webview/dist/rendered-workspace.js"></script>
</body>
</html>
```

## What each side may call

The three webviews run behind the Tauri isolation pattern. The hook in `src/isolation/index.js` lets through four commands only:

| Command | Who uses it |
|---|---|
| `plugin:event\|emit` | All three, through `IPCHandler.emit` and the storage polyfill |
| `plugin:event\|listen` | All three, through `IPCHandler.initListener` |
| `plugin:event\|unlisten` | All three, on page unload |
| `plugin:opener\|open_url` | Rendered, from `externalLinkPolyfill.js` |

For the event commands, the event name must be one of `rendered-ipc-message`, `background-ipc-message`, `rendered-ipc-forward`, `background-ipc-forward`, `tray-ipc-message`, `tray-ipc-forward`, and an emitted payload must be a plain object with a non-empty `topic` string. The details of the hook and the Rust routing are in [IPC](../ipc/README.md) and [Security](../security/README.md).

:::note
The Content Security Policy keeps each webview inside its lane. Rendered and the popup have `connect-src` set to the IPC endpoints and their own origin only, so they cannot reach the API even if a component tried. Background has no HTTPS host in `connect-src` either: every API call goes through the fetch polyfill and Rust.
:::

## Related

- [Background webview](background-webview.md): entry points and boot sequence per mode.
- [Rendered webview](rendered-webview.md): the React apps per mode.
- [Tray popup webview](tray-webview.md): the quick access popup.
- [JavaScript IPC client](ipc-client.md): the `IPCHandler` of each webview.
- [Bundling and embedding](bundling.md): how the seven bundles are built and served.
- [IPC](../ipc/README.md): how Rust routes the topics.
