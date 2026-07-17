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

## Entry points

Each entry point installs its polyfills, creates the port and the storage, and renders the root component into a new `div` appended to `body`. React 17's `ReactDOM.render` is used.

```js title="apps/rendered-webview/index-workspace.js"
import "./src/polyfill/browserPolyfill";
import "./src/polyfill/browserSecurityPolyfill";
import AppWorkspace from "./src/AppWorkspace";
import IPCHandler from "./src/shared/IPCHandler";
import React from "react";
import ReactDOM from "react-dom";
import WebviewStorage from "./src/shared/WebviewStorage";
import "./src/polyfill/dragAndDropPolyfill"
import "./src/polyfill/externalLinkPolyfill"
import { setFetchPolyfillPort } from "./src/polyfill/fetchPolyfill"

export async function main() {
    const channel = new IPCHandler();
    setFetchPolyfillPort(channel);
    const storage = new WebviewStorage().storage;
    const domContainer = document.createElement("div");
    document.body.appendChild(domContainer);
    ReactDOM.render(<AppWorkspace port={channel} storage={storage} />, domContainer);
}

main()
```

| Polyfill | Import | Auth | Workspace |
|---|---|---|---|
| `browserPolyfill` | Yes | Yes | Yes |
| `browserSecurityPolyfill` | Yes | Yes | Yes |
| `externalLinkPolyfill` | Yes | Yes | Yes |
| `fetchPolyfill` with `setFetchPolyfillPort` | No | Yes | Yes |
| `dragAndDropPolyfill` | No | No | Yes |

`port` and `storage` are the two props every styleguide app expects. In the browser extension they are a `chrome.runtime` port and `browser.storage`. Here they are `IPCHandler` and `WebviewStorage`, so the styleguide components run without change.
