---
title: What runs where
sidebar_position: 2
---

# What runs where

This page maps the JavaScript of Passbolt Desktop: which code runs in which webview, in which mode, and what each side may and may not do.

## Two webviews, two apps

The repository holds two independent npm projects under `apps/`. Each one builds its own bundles, has its own `package.json`, `node_modules`, webpack and Jest configuration.

| | Rendered webview | Background webview |
|---|---|---|
| Folder | `apps/rendered-webview` | `apps/background-webview` |
| Tauri label | `rendered-webview` | `background-webview` |
| Window | Visible, titled **Passbolt**, 1024 x 768 | Always hidden, `skip_taskbar(true)` |
| What it runs | React 17 applications built from `passbolt-styleguide` components | `passbolt-browser-extension` controllers, models and services, with OpenPGP.js |
| Package version | `2.0.1` | `2.1.0` |
| Main dependencies | `react@17.0.2`, `react-dom@17.0.2`, `react-router-dom@^5.2.0`, `react-i18next@^11.8.5`, `passbolt-styleguide@^5.11.3`, `@tauri-apps/api@^2.6.0`, `@tauri-apps/plugin-opener@^2.4.0` | `passbolt-browser-extension@5.11.1` (pinned), `openpgp@^6.1.1`, `passbolt-styleguide@^5.11.3`, `@tauri-apps/api@^2.6.0`, `buffer`, `stream-browserify`, `validator`, `formdata-node` |
| Talks to the Passbolt API | Never: its CSP has no HTTPS `connect-src` | Only through Rust: `window.fetch` is replaced by an IPC proxy |
| Holds the private key | Never | Yes, in the extension's `Keyring` and `_passbolt_data` |
| Tauri capability | `src-tauri/capabilities/rendered-webview.json`: events plus `opener:allow-open-url` for three URL patterns | `src-tauri/capabilities/background-webview.json`: events only |

The Rendered webview is a pure view. Every action the user takes becomes a topic sent to Background, through Rust. Background does the work with the browser extension code and answers.

```mermaid
flowchart LR
  subgraph RV["Rendered webview"]
    APP["AppImport / AppAuthentication / AppWorkspace"]
    RIPC["IPCHandler, rendered side"]
    WS["WebviewStorage + renderedStore"]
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
  RIPC --> WS
```

## Three modes, six bundles

The app has three modes. Rust decides the first one at startup in `src-tauri/src/main.rs`: `Auth` when the OS keyring holds an account, `Import` otherwise. Each mode loads its own pair of bundles.

| Mode | When | Rendered bundle and root component | Background bundle and main class |
|---|---|---|---|
| Import | No account stored yet | `rendered-import.js`, `AppImport` | `background-import.js`, `MainImport` |
| Auth | Sign in with the passphrase | `rendered-auth.js`, `AppAuthentication` | `background-auth.js`, `MainAuth` |
| Workspace | After sign in, and after MFA | `rendered-workspace.js`, `AppWorkspace` | `background-workspace.js`, `MainWorkspace` |

A mode change is a full page navigation of the webview to another `index-MODE.html`. Nothing in JavaScript memory survives it, except what was written to `sessionStorage` (see [storage sync](storage-sync.md)).
