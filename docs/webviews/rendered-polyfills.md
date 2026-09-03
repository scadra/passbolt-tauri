---
title: Rendered polyfills
sidebar_position: 9
---

# Rendered polyfills

This page describes the shims of the visible webview: how it marks itself as the desktop app, loads its locale files, opens external links and makes drag and drop work.

The files are in `apps/rendered-webview/src/polyfill/`. Unlike Background, Rendered needs no `chrome.*` API: the styleguide components only use the `port` and `storage` props.

## Summary

| File | What it changes | Modes |
|---|---|---|
| `browserPolyfill.js` | `window.chrome.webview = true` | all, and the tray popup |
| `browserSecurityPolyfill.js` | Blocks browser shortcuts and the native context menu | all, and the tray popup |
| `externalLinkPolyfill.js` | `window.open` and clicks on external links open the system browser | import, auth, workspace; not the tray popup |
| `fetchPolyfill.js` | `fetch` of `passbolt://` assets goes through IPC | auth, workspace |
| `dragAndDropPolyfill.js` | Rebuilds HTML5 drag and drop from mouse events | workspace |

## Desktop marker

```js title="apps/rendered-webview/src/polyfill/browserPolyfill.js"
window.chrome = window.chrome || {};
window.chrome.webview = true;
```

The name comes from WebView2, used by the Windows version of Passbolt Desktop. The styleguide tests `window.chrome?.webview` to switch to its desktop behaviour: see [Rendered webview](rendered-webview.md).

## Keyboard and context menu lock

The same file as in Background: browser shortcuts (reload, view source, find, print, open, downloads, and `F3`, `F5`, `F10`) and the native context menu are blocked in the capture phase. The styleguide's own React context menus still open: their `onContextMenu` handlers run `ContextualMenuContext.show()` before the default action is cancelled. See [Background polyfills](background-polyfills.md) for the full list.

## Locale files through IPC

The styleguide's `TranslationProvider` loads its JSON files with `fetch`. WKWebView refuses `fetch()` on a custom scheme such as `passbolt://`, and the Rendered CSP allows `connect-src` only for the IPC endpoints and its own origin. `fetchPolyfill.js` sends these requests to Rust instead.

```js title="apps/rendered-webview/src/polyfill/fetchPolyfill.js"
if (!url.startsWith('passbolt://') || !_port) {
  return originalFetch(input, init);
}
const pathMatch = url.match(/\.passbolt\.local\/apps\/rendered-webview\/dist\/(.+)$/);
if (!pathMatch) {
  return originalFetch(input, init);
}
const result = await _port.request('passbolt.rendered.asset-fetch', pathMatch[1]);
```

1. Only URLs starting with `passbolt://` and containing `.passbolt.local/apps/rendered-webview/dist/` are proxied. Everything else goes to the original `fetch`.
2. The path after `dist/`, such as `locales/fr-FR/common.json`, is sent with `passbolt.rendered.asset-fetch`.
3. Rust's `asset_service::resolve_asset` refuses empty, absolute or `..` paths, looks the file up in the embedded Rendered `dist/`, and retries `locales/X` as `locales/passbolt-X`. It answers `{status, body, encoding, headers}`: text as UTF-8, binary as base64.
4. The polyfill decodes base64 into a `Uint8Array` and returns `new Response(body, {status, headers})`.

:::caution
The regular expression expects the host to end in `.passbolt.local`, the suffix used before `config::DOMAIN_SUFFIX` became `.passbolt.localhost`. A URL such as `passbolt://UUID.passbolt.localhost/apps/rendered-webview/dist/locales/fr-FR/common.json` does not match, so with the current hosts these requests fall through to the native `fetch`. The IPC path above only runs for URLs that still use the old suffix.
:::

The port is set by `setFetchPolyfillPort(channel)` in `index-auth.js` and `index-workspace.js`. `index-import.js` does not import the polyfill, so the import app fetches its locale files with the native `fetch`. On Windows, page URLs start with `https://passbolt.`, not `passbolt://`, so the polyfill lets them through and WebView2 loads the file through the protocol handler.

## External links

The Rendered webview must never navigate away to another site: Rust's navigation guard blocks it. Help links and the like must open in the user's browser. `externalLinkPolyfill.js` does it with the Tauri opener plugin.

| Hook | Behaviour |
|---|---|
| `window.open(url, ...)` | If `url` is external, calls `openUrl(url)` from `@tauri-apps/plugin-opener` and returns a stub window `{closed: true, close, focus, blur, postMessage}`. Otherwise calls the original `window.open`. |
| `click` on `document`, capture phase | Finds the closest `a` ancestor of the target. If its `href` is external, cancels the click and calls `openUrl(href)`. Runs before React handlers. |

A URL is external when its protocol is `http:` or `https:` and its host differs from the page's host. A URL that `new URL` cannot parse is external if it starts with `http://` or `https://`.

`openUrl` only succeeds for the URLs the Rendered capability allows (`src-tauri/capabilities/rendered-webview.json`): `https://help.passbolt.com/*`, `https://www.passbolt.com/*` and `https://en.wikipedia.org/wiki/Phishing`. Failures are logged outside production builds and otherwise ignored.

## Drag and drop

Native HTML5 drag and drop does not work reliably in the webviews: the comments name WebView2, whose native drag swallows the mouse events. The styleguide uses drag and drop to move resources and folders into folders. `dragAndDropPolyfill.js` rebuilds it from mouse events, in the workspace only.

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Pressed: mousedown, left button, on a draggable ancestor
  Pressed --> Dragging: mousemove beyond 5 px, dispatch dragstart
  Dragging --> Dragging: mousemove, move ghost, dispatch dragleave and dragover
  Dragging --> Idle: mouseup, dispatch drop then dragend
  Pressed --> Idle: mouseup, dispatch dragend
```

Details:

- `mousedown` with the left button on an element that has, or is inside, `draggable="true"` calls `preventDefault()` to stop the native drag, and records the start point.
- The drag starts only after the pointer moves 5 px in either direction, so a click stays a click. It creates one `MockDataTransfer` for the whole drag and dispatches `dragstart` on the dragged element.
- Events are `MouseEvent`s with a `dataTransfer` property set to the mock. They bubble and are cancelable.
- `MockDataTransfer` implements `setData`, `getData`, `clearData`, `files`, `items`, `types`, `dropEffect` (`move`) and `effectAllowed` (`all`). Its `setDragImage(element, x, y)` clones the element on the next animation frame, gives it the id `drag-image`, positions it absolutely at the pointer with `z-index: 9999` and `pointer-events: none`, and appends it to `body`.
- On each move, the ghost (`#drag-image`) follows the pointer with a CSS `transform`. It is hidden for a moment to find the element under the pointer with `document.elementFromPoint`, which gets `dragover` on every move (the styleguide opens folders on a long drag over). Leaving an element dispatches `dragleave`.
- `mouseup` dispatches `drop` on the element under the pointer, removes the ghost, dispatches `dragend` on the dragged element and resets the state.

## Related

- [Rendered webview](rendered-webview.md): the apps that use these shims.
- [Background polyfills](background-polyfills.md): the security lock shared by the webviews.
- [Tray popup webview](tray-webview.md): which polyfills the popup loads.
- [Bundling and embedding](bundling.md): where the locale files and themes come from.
- [Security](../security/README.md): the opener allow list and the navigation guard.
