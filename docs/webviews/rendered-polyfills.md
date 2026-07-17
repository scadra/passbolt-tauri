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
| `browserPolyfill.js` | `window.chrome.webview = true` | all |
| `browserSecurityPolyfill.js` | Blocks browser shortcuts and the native context menu | all |
| `externalLinkPolyfill.js` | `window.open` and clicks on external links open the system browser | all |
| `fetchPolyfill.js` | `fetch` of `passbolt://` assets goes through IPC | auth, workspace |
| `dragAndDropPolyfill.js` | Rebuilds HTML5 drag and drop from mouse events | workspace |

## Desktop marker

```js title="apps/rendered-webview/src/polyfill/browserPolyfill.js"
window.chrome = window.chrome || {};
window.chrome.webview = true;
```

The name comes from WebView2, used by the Windows version of Passbolt Desktop. The styleguide tests `window.chrome?.webview` to switch to its desktop behaviour: see [Rendered webview](rendered-webview.md).
