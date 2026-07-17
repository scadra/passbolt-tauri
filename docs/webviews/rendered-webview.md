---
title: Rendered webview
sidebar_position: 8
---

# Rendered webview

This page describes the visible webview: its three React apps, how they mount `passbolt-styleguide` components with a port and a storage, and how they wait for Background before showing anything.

## Layout of `apps/rendered-webview`

| Path | Content |
|---|---|
| `index-import.js`, `index-auth.js`, `index-workspace.js` | Entry points, one per mode. |
| `src/AppImport.js`, `src/AppAuthentication.js`, `src/AppWorkspace.js` | The root components. |
| `src/components/RenderedWebview.js` | Wrapper of every app: listens to the storage topics. |
| `src/components/OrchestrateLoginBoxMain.js` | The desktop version of the login box state machine. |
| `src/contexts/ResourcesWebviewContext.js` | Opens the password list when the resources arrive. |
| `src/shared/IPCHandler.js` | The port, plus `renderedStore`. See [JavaScript IPC client](ipc-client.md). |
| `src/shared/WebviewStorage.js` | The `storage` object given to the apps. See [Storage sync](storage-sync.md). |
| `src/polyfill/` | Browser, security, fetch, external link and drag and drop shims. See [Rendered polyfills](rendered-polyfills.md). |
| `src/js/Stylesheet.js` | Plain script, not bundled: picks the CSS theme. |
| `img/`, `fonts/` | Static images (`img/logo/icon-90.jpg`, `img/controls/infinite-bar.gif`) and a font. |
| `test/jest.setup.js` | Jest setup. See [Testing](testing.md). |
