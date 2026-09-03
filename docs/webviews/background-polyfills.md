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

## `chrome.storage.local`

The storage polyfill keeps every key in a module-level `Map`, with no size limit (the resources cache can reach about 15 MB). It also copies `_passbolt_data` to `sessionStorage`, and sends every change to Rendered (and, through Rust, to the tray popup) over IPC.

The `sessionStorage` copy is how the account crosses the navigation from auth to workspace: the `Map` dies with the page, `sessionStorage` stays with the origin, and `get` falls back to it. The workspace Background has no other way to get its account: see [Storage sync](storage-sync.md#how-_passbolt_data-survives-navigation).

| Method | Behaviour |
|---|---|
| `get(key, callback)` | Reads the first key of an array, or the key itself. Looks in the `Map`, then in `sessionStorage`. Parses the stored JSON. Resolves with `{[key]: value}`, `undefined` when missing. If a `callback` is given, it is called with `{_passbolt_data: value}` whatever the key. |
| `set(object)` | Writes the first key of the object only, serialised with `JSON.stringify`. Mirrors `_passbolt_data` to `sessionStorage`. Queues an update for Rendered. Returns nothing. |
| `set(key, value)` | Two-argument form: stores `value` as given (expected to be a string already). Same mirroring and queueing. |
| `remove(key)` | Deletes from the `Map` (and `sessionStorage` for `_passbolt_data`), then emits `passbolt.background.localstorage-delete` with the key. |
| `clear()` | Clears the `Map` and all of `sessionStorage`, then emits `passbolt.background.localstorage-clear`. |
| `_flush()` | Sends the queued updates now. `IPCHandler.emit` calls it before sending any response. |

The callback quirk exists because the only callback-style caller is the extension's legacy `sdk/storage.js`, which reads `_passbolt_data` and nothing else.

:::caution
`set` with an object writes only its first key, and `get` with an array reads only its first key. The extension code calls them one key at a time. Code that relies on multi-key reads or writes would silently lose data.
:::

Writes are debounced: each `set` resets a 50 ms timer, and only the latest value per key is kept. When the timer fires, `_flush` emits one `passbolt.background.localstorage-update` per key, with `{key, value}`. The batching keeps a burst of writes from flooding the macOS main thread. [Storage sync](storage-sync.md) follows these messages to Rendered.

The polyfill only installs itself when `window.chrome.storage?.local` is missing, then freezes `chrome.storage.local`, except under Jest (`typeof jest !== 'undefined'`), where tests need to spy on its methods.

## `chrome.storage.session`

```js title="apps/background-webview/src/polyfill/sessionStoragePolyfill.js"
import SessionStoragePolyfill from "passbolt-browser-extension/src/all/common/polyfill/sessionStoragePolyfill";
window.chrome.storage.session = new SessionStoragePolyfill();
```

This is the extension's own shim. It stores deep copies of the values in an in-memory object, with promise-based `get(key)`, `set(object)`, `remove(key)` and `clear()`. `get()` with no key returns everything. The data dies with the page, at every mode change. The extension keeps the passphrase there through `PassphraseStorageService`, which is why Rust carries the passphrase across the auth to workspace navigation itself.

## `chrome.alarms`

`AlarmsPolyfill` maps the alarms API onto timers. `create(name, options)` picks a timer pattern from the options:

| Options | Timer | Stored alarm |
|---|---|---|
| `when` only | One `setTimeout` at `when - Date.now()` | `{name, scheduledTime}` |
| `periodInMinutes` and `when` | `setTimeout` until `when`, then `setInterval` every period | `{name, periodInMinutes, scheduledTime}` |
| `periodInMinutes` and `delayInMinutes` | `setTimeout` for the delay, then `setInterval` every period | `{name, periodInMinutes, scheduledTime}` |
| `periodInMinutes` only | `setInterval` every period, first trigger after one period | `{name, periodInMinutes}` |
| `delayInMinutes` only | Nothing is created | none |

`get(name)` returns the alarm or `null`, `getAll()` returns all alarms, `clear(name)` and `clearAll()` stop the timers and forget the alarms.

`onAlarm` is an `OnAlarmEvent` with `addListener`, `removeListener`, `hasListener` and `triggerAlarm`. `addListener` first removes the same callback, so a listener registered twice runs once. This guards against the duplicate listener loop seen in the desktop app.

Limits:

- Alarms live in the page. A mode change drops them, and they do not fire while the machine sleeps the way browser alarms catch up.
- `create` with `delayInMinutes` and no period creates no alarm, unlike the WebExtensions API.
- `scheduledTime` is not updated after each periodic trigger.

## `chrome.commands`

`CommandsPolyfill` exposes `onCommand`, an `OnAlarmEvent` instance. Listeners can be added, but nothing ever triggers it: there are no keyboard commands in the desktop app.

## `chrome.cookies`

```js title="apps/background-webview/src/polyfill/cookiePolyfill.js"
async get(cookie) {
  const cookieValue = await this.port.request("passbolt.background.get-cookie", cookie.name);
  return {value: cookieValue};
}
```

Only `get` exists, and only `cookie.name` is used: the `url` is ignored. Rust answers from the cookie jar its HTTP proxy keeps for the trusted domain (`cookie_service::get_cookie`), or `null`. The extension uses it to read `csrfToken` in `User.retrieveAndStoreCsrfToken`, for example when Rendered reports it is ready (`DesktopRenderedIsReadyController`).

## `chrome.scripting`

`scriptingPolyfill.js` installs the extension's `ScriptingPolyfill`, which maps `executeScript` and `insertCSS` onto `chrome.tabs`. There are no tabs in Background, so these calls would fail. The extension modules the desktop app loads do not inject scripts.

## `window.fetch`

The Background CSP has no HTTPS host in `connect-src`, and WKWebView refuses `fetch()` from a page served on a custom scheme. `fetchPolyfill.js` replaces `window.fetch` so the API calls of the extension go through Rust.

```mermaid
sequenceDiagram
  participant EXT as Extension code
  participant FP as fetchPolyfill
  participant IPC as IPCHandler
  participant Rust as Rust http_fetch_service
  participant API as Passbolt API
  EXT->>FP: fetch https://passbolt.example.com/auth/verify.json
  FP->>FP: normalise headers and body to strings
  FP->>IPC: request passbolt.http.fetch with url, method, headers, body
  IPC->>Rust: background-ipc-message
  Rust->>Rust: classify_origin, add session cookies
  Rust->>API: reqwest
  API-->>Rust: response
  Rust-->>IPC: requestId SUCCESS with status, headers, body
  IPC-->>FP: resolve
  FP-->>EXT: new Response body, status, headers
```

What the polyfill does with a call:

| Input | Handling |
|---|---|
| URL not starting with `https://`, or containing `ipc.localhost` | Passed to the original `fetch`. This covers `passbolt://`, `data:`, `blob:` and Tauri's own IPC on Windows (`https://ipc.localhost/`). |
| Headers as `Headers`, array of pairs or object | Flattened into a plain object. |
| Body as `ArrayBuffer` or `Uint8Array` | Decoded to text with `TextDecoder`. |
| Body as `FormData` | Encoded with `URLSearchParams`, and `content-type` set to `application/x-www-form-urlencoded` if absent. |
| Body as `URLSearchParams` or `Blob` | Converted to text. |
| `Request` object | URL, method and body (`clone().text()`) are read from it. |

The answer is rebuilt with `new Response(result.body, {status, headers})`. The Rust side only accepts the trusted domain of the account and the pwned passwords range API; any other host is refused. See [IPC](../ipc/README.md) and [Security](../security/README.md).

:::note
Bodies travel as strings. Binary request bodies are decoded as UTF-8 text, so a non-text upload would be altered. Response bodies come back as the string Rust puts in `body`.
:::

## Keyboard and context menu lock

`browserSecurityPolyfill.js` is shared word for word with Rendered. It listens in the capture phase and calls `preventDefault()` and `stopImmediatePropagation()` on:

- The function keys `F3`, `F5` and `F10`, with any modifier.
- These combinations, with `meta` or `ctrl`: `r` and `shift+r` (reload), `u` (view source), `f`, `g` and `shift+g` (find), `p` (print), `o` (open), `j` (downloads).

It also blocks the native `contextmenu` event. Copy, paste, cut, select all, undo, redo and Tab navigation still work. Developer tools are controlled natively with `.devtools(cfg!(debug_assertions))` on the webview builder.

## Related

- [Storage sync](storage-sync.md): where the `localstorage-update` messages go.
- [JavaScript IPC client](ipc-client.md): the `request` call used by the cookie and fetch polyfills.
- [Rendered polyfills](rendered-polyfills.md): the shims of the visible webview.
- [Security](../security/README.md): why fetch is proxied and which hosts are allowed.
