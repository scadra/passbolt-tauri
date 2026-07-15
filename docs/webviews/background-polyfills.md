---
title: Background polyfills
sidebar_position: 4
---

# Background polyfills

This page describes, API by API, how the Background webview fakes the WebExtensions environment the browser extension code expects, and where each shim stops.

The extension code calls `chrome.*` and `browser.*` as it would in a Chrome or Firefox extension. A Tauri webview is a plain page: none of these APIs exist. The files in `apps/background-webview/src/polyfill/` create them, in the order the entry points import them (see [Background webview](background-webview.md)).

## Summary

| API | File | Backed by | Frozen |
|---|---|---|---|
| `window.chrome`, `global.browser` | `browserPolyfill.js` | A plain object | No |
| Keyboard and context menu lock | `browserSecurityPolyfill.js` | DOM listeners | n/a |
| `chrome.commands` | `commandPolyfill.js` | An event with no source | Yes |
| `chrome.desktop` | `desktopPolyfill.js` | The value `true` | No |
| `chrome.storage.local` | `storagePolyfill.js` | An in-memory `Map`, `sessionStorage`, IPC sync to Rendered | Yes |
| `chrome.runtime` | `runtimePolyfill.js` | Constants | Yes |
| `chrome.alarms` | `alarmPolyfill.js` | `setTimeout` and `setInterval` | Yes |
| `chrome.cookies` | `cookiePolyfill.js` | IPC to Rust, `passbolt.background.get-cookie` | Yes |
| `chrome.scripting` | `scriptingPolyfill.js` | The extension's own `ScriptingPolyfill` | Yes |
| `chrome.storage.session` | `sessionStoragePolyfill.js` | The extension's own `SessionStoragePolyfill`, in memory | Yes |
| `window.fetch` for `https://` | `fetchPolyfill.js` | IPC to Rust, `passbolt.http.fetch`, then `reqwest` | No |

APIs not listed here, such as `chrome.tabs`, `chrome.i18n`, `chrome.action` or `chrome.storage.onChanged`, are not shimmed in Background. The desktop entry points never load the extension modules that need them: see [Browser extension reuse](extension-reuse.md).

## `window.chrome` and `browser`

```js title="apps/background-webview/src/polyfill/browserPolyfill.js"
window.chrome = window.chrome || {};
global.browser = window.chrome;
```

The extension code uses both names. With the alias, `browser.alarms` and `chrome.alarms` are the same object. Webpack provides `global` in the browser bundle.

## `chrome.desktop`

`desktopPolyfill.js` sets `window.chrome.desktop = true`. It is a marker for code that needs to know it runs inside the desktop app.

## `chrome.runtime`

```js title="apps/background-webview/src/polyfill/runtimePolyfill.js"
window.chrome.runtime = {
  id: {},
  lastError: null,
  getManifest: () => ({version}),
  getURL: () => ""
};
Object.freeze(window.chrome.runtime);
```

| Member | Value | Effect on the extension code |
|---|---|---|
| `id` | `{}` | Truthy, so checks for "running as an extension" pass. |
| `lastError` | `null` | Callback-style code such as the extension's `sdk/storage.js` sees no error. |
| `getManifest()` | `{version}` from `apps/background-webview/package.json` (`2.1.0`) | `passbolt.addon.get-version` returns this version. `manifest_version` is undefined, so the clipboard provider picks `navigator.clipboard`. |
| `getURL()` | `""` | Any extension resource URL resolves to an empty string. |

There is no `sendMessage`, `connect`, `onMessage` or `onInstalled`: messaging goes through `IPCHandler` instead.
