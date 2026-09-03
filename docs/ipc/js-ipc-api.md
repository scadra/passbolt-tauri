---
title: JS IPC API
sidebar_position: 8
---

# JS IPC API

This page documents `IPCHandler`, the class each webview uses to send and receive IPC messages, the way it logs, and the code that wraps it.

## Two copies of one class

| File | Listens on | Emits on | Instance |
|---|---|---|---|
| `apps/rendered-webview/src/shared/IPCHandler.js` | `rendered-ipc-forward` by default | `rendered-ipc-message` by default | `new IPCHandler()` in `index-import.js`, `index-auth.js`, `index-workspace.js`, passed to the React app as the `port` prop. |
| same file, tray popup | `tray-ipc-forward` | `tray-ipc-message` | `new IPCHandler({forwardEvent: "tray-ipc-forward", messageEvent: "tray-ipc-message", debugLabel: "tray"})` in `index-tray.js`, passed to `ExtQuickAccess` as `port`. |
| `apps/background-webview/src/shared/IPCHandler.js` | `background-ipc-forward` | `background-ipc-message` | `IPCHandler.getInstance()`, a singleton, wrapped as `{port: IPCHandler.getInstance()}` in `main-import.js`, `main-auth.js`, `main-workspace.js`. |

The API is the `port` API of the passbolt browser extension (`on`, `once`, `emit`, `request`), so the controllers of `passbolt-browser-extension` and the components of `passbolt-styleguide` run unchanged. The two copies differ in a few points, listed at the end of this page.

Both import `listen` and `emit` from `@tauri-apps/api/event`, and `v4` from `uuid`.

## Constructor and `initListener`

The Rendered constructor takes one optional object:

| Option | Default | Description |
|---|---|---|
| `forwardEvent` | `"rendered-ipc-forward"` | The Tauri event the listener subscribes to, Rust to webview. |
| `messageEvent` | `"rendered-ipc-message"` | The Tauri event `emit` uses, webview to Rust. |
| `debugLabel` | `"rendered"` | The label of the log lines, `[IPC rendered]` or `[IPC tray]`. |

The Background constructor takes none. Both set up the listener table and the request queue, then call `initListener()`, which:

1. Calls `listen(<forward event>, event => this._onMessage(event))` and keeps the unlisten function in `_globalUnlisten`.
2. Adds a `beforeunload` listener that calls `destroy()`, so that the listener of the old page does not leak across mode transitions.
3. In Background only: emits `{topic: "passbolt.background.listener-ready"}`. Rust answers with the account kit. See [Buffering and the ready handshake](buffering-and-ready.md).

The Rendered copy stores the Promise of `initListener()` in `ready`. The tray awaits `channel.ready` before it sends `passbolt.tray.is-ready`, so that no message from Rust arrives before the listener exists.

Background uses a singleton to avoid two `listener-ready` signals and a double account kit delivery.

## on

Call a function each time a message with this topic arrives.

| Parameter | Type | Required | Description |
|---|---|---|---|
| `name` | `string` | Yes | A topic, or a request ID. |
| `callback` | `function` | Yes | Called with the arguments spread from the envelope. |

Returns nothing.

### Answer a request in Background

This is the shape of every controller of the extension; `getLocale` stands for the work it does.

```js
worker.port.on("passbolt.locale.get", async requestId => {
  try {
    const locale = await getLocale();
    worker.port.emit(requestId, "SUCCESS", locale);
  } catch (error) {
    worker.port.emit(requestId, "ERROR", error);
  }
});
```

### Listen to the storage sync in Rendered

```js
port.on("passbolt.rendered.localstorage-update", ({key, value}) => {
  window.dispatchEvent(new StorageEvent("storage", {key, newValue: value}));
});
```

## once

Same as `on`, but the listener is removed after its first call. `request` uses it on the request ID.

```js
channel.once("passbolt.background.is-ready", resolve);
```

## emit

Send a message without waiting for an answer.

```js
await port.emit(topic, ...args);
await port.emit(requestId, "SUCCESS", result);
await port.emit(requestId, "ERROR", error);
await port.emit(envelope);
```

| Call | Envelope sent |
|---|---|
| `emit(topic)` | `{topic, status: null, message: null}` in Background, `{topic, status: null, message: undefined}` in Rendered. |
| `emit(topic, value)` | `{topic, status: null, message: value}` |
| `emit(topic, first, second)` | Background: `message: [first, second]`. Rendered: `message: first`, the other arguments are dropped. |
| `emit(id, "SUCCESS", result)` | `{topic: id, status: "SUCCESS", message: result}` |
| `emit(id, "ERROR", error)` | `{topic: id, status: "ERROR", message: error}` |
| `emit({...})` | The object as is. `request` uses this form. |

Background passes `message` through `JSON.parse(JSON.stringify(...))`, so it sends plain JSON, and drops a call with no envelope (`emit()` or `emit(null)`) with a `Logger.warn`. When `status` is set, Background first awaits `window.chrome.storage.local._flush()`, so pending storage updates leave before the response.

Returns a Promise that resolves when Tauri has accepted the emit.

### Announce the workspace is ready

```js
this.worker.port.emit(BACKGROUND_READY);
```

### Report the height of the tray popup

```js
this.props.context.port.emit("passbolt.quickaccess.update-window-height", height);
```

## request

Send a request and wait for its answer.

| Parameter | Type | Required | Description |
|---|---|---|---|
| `message` | `string` | Yes | The topic. |
| `...args` | any | No | The arguments, sent as the array `message`. |

Returns a `Promise` that resolves with the `message` of a `SUCCESS` answer and rejects with the `message` of an `ERROR` answer.

What it does:

1. Waits for a free slot: at most `_maxConcurrentRequests` (1) request is in flight per `IPCHandler`; others wait in `_requestQueue`.
2. Generates `requestId = uuidv4()` and adds it to `_pendingRequestIds`.
3. Starts a 1 second timer that releases the slot if no answer came (`_releaseRequestSlot`), to avoid a deadlock. The Promise keeps waiting.
4. Registers `once(requestId, (status, ...args) => ...)`.
5. Emits `{topic: message, requestId, message: args}`.

### Read the organization settings from Rendered

```js
const settings = await this.props.port.request("passbolt.organization-settings.get");
```

### Fetch through Rust from Background

`apps/background-webview/src/polyfill/fetchPolyfill.js` replaces `window.fetch`:

```js
const result = await ipc.request("passbolt.http.fetch", {url, method, headers, body});
```

:::caution
Because of the 1 second slot release, a slow request does not block the queue forever, but several requests can then be in flight at once. A request that never gets an answer leaves its Promise pending: Rust drops a response after 30 minutes, and some topics, such as `passbolt.rendered.is-ready`, never get one.
:::

## destroy

Calls the Tauri unlisten function, empties `_listeners`, `_eventListeners` and `_pendingRequestIds`, and drops the queued requests. It is called on `beforeunload`.

## Logging

### `describeMessage`

Each copy defines `describeMessage(message)`, a module function that describes a message by its shape and size, never by its content: a message may hold a passphrase, a private key or decrypted secrets.

| `message` | Description |
|---|---|
| `null` or `undefined` | `"null"` or `"undefined"` |
| a string | `string(<length>)` |
| an array | `array(<length>)` |
| an object with a string `body` (a `FetchResponse`) | `response(status <status>, body <length>B)` |
| any other object | `object(<number of keys> keys)` |

`_onMessage` uses it in the line it logs for every message it receives. The Rendered `emit` logs the topic, the request ID and the status, not the message.

### `Logger`

`apps/rendered-webview/src/shared/Logger.js` and `apps/background-webview/src/shared/Logger.js` export `Logger` with `debug`, `info`, `warn` and `error`. Each prefixes the line with `[Rendered]` or `[Background]` and writes to the matching `console` method, only when `process.env.NODE_ENV` is not `production`. The rule `.claude/rules/use-logger-not-console.md` asks for `Logger` in `apps/*/src/`, with a bracketed area tag.

:::caution
The two `IPCHandler` files still log with `console.log` and `console.error`; only the missing envelope warning of Background goes through `Logger`. The Rendered `request` logs the arguments of an `ERROR` answer as they are. Both `webpack.config.js` set `mode: "development"`, and the `build` scripts pass no other mode, so `Logger` writes in the current builds too.
:::

## Code that wraps `IPCHandler`

### Background

| File | Uses | Topic |
|---|---|---|
| `src/polyfill/fetchPolyfill.js` | `request` | `passbolt.http.fetch`: every `fetch` to the API goes through Rust. |
| `src/polyfill/cookiePolyfill.js` | `request` | `passbolt.background.get-cookie`: `chrome.cookies.get`. |
| `src/polyfill/storagePolyfill.js` | Tauri `emit` directly | `passbolt.background.localstorage-update`, `-delete`, `-clear`. |
| `src/services/alarm/authSessionCheckService.js` | `emit` | `passbolt.auth.after-logout` when the session check finds the user signed out. |
| `src/main-auth.js` | `on`, `emit` | Waits for `passbolt.account.set-current`, then runs `DesktopSetAccountController`. Answers `passbolt.sso.get-local-configured-provider` with `null` (no SSO on desktop) and `passbolt.quickaccess.prepare-resource` with an empty resource, for the tray. |
| `src/main-workspace.js` | `on`, `emit` | `passbolt.background.clipboard-set-text` from the overridden `navigator.clipboard.writeText`, the `passbolt.quickaccess.prepare-resource` stub, and `passbolt.background.is-ready`. |
| `src/controllers/*`, `src/events/*`, `src/services/exportResourcesFilesService.js` | `on`, `emit`, `request` | The desktop controllers: `passbolt.auth.after-login`, `passbolt.auth.redirect-to-mfa`, `passbolt.auth.logout`, `passbolt.background.authentication-error`, `passbolt.background.save-account`, `passbolt.background.rotate-private-key`, `passbolt.background.download-file`, `passbolt.background.set-theme`, `passbolt.background.set-locale`, `passbolt.background.set-security-token`. |

The constants of these topics are in `apps/background-webview/src/enumerations/appEventEnumeration.js`.

### Rendered and the tray

| File | Uses | Topic |
|---|---|---|
| `src/polyfill/fetchPolyfill.js` | `request` | `passbolt.rendered.asset-fetch`, for `passbolt://` URLs under `/apps/rendered-webview/dist/`. The port is set by `setFetchPolyfillPort`. |
| `src/shared/WebviewStorage.js` | `renderedStore` | Reads the storage copy that `_handleEarlyStorageSync` fills. |
| `src/components/RenderedWebview.js` | `on`, `request` | The three `passbolt.rendered.localstorage-*` topics; `passbolt.rendered.is-ready` on the first `resources` update. |
| `src/AppAuthentication.js` | `on`, `emit`, `request` | `passbolt.background.is-ready`, `passbolt.rendered.is-ready`, `passbolt.organization-settings.get`, `passbolt.addon.get-version`, `passbolt.locale.get`. |
| `src/AppImport.js` | `request` | `passbolt.rendered.is-ready`. |
| `index-tray.js` | `once`, `emit` | `passbolt.tray.is-ready`, then waits for `passbolt.background.is-ready` before it mounts `ExtQuickAccess`, which sends its own topics through the same port. |

:::note
The asset fetch polyfill matches `.passbolt.local/apps/rendered-webview/dist/` in the URL, while `config::DOMAIN_SUFFIX` is `.passbolt.localhost`. A URL that does not match falls through to the original `fetch`.
:::

## Differences between the two copies

| Point | Rendered and tray | Background |
|---|---|---|
| Instance | `new IPCHandler(options)` per page | `IPCHandler.getInstance()` |
| Channels | Set by `forwardEvent` and `messageEvent` | Fixed |
| `ready` Promise | Yes | No |
| `listener-ready` | Not sent | Sent from `initListener` |
| `emit` with several arguments | Keeps the first | Sends them as an array |
| `emit` payload | Sent as is | Deep-copied through JSON |
| Storage flush before a response | No | Yes, `_flush()` |
| Storage sync | `_handleEarlyStorageSync` fills `renderedStore` before dispatch | None |
| Extra export | `renderedStore` | None |
| Logging | `describeMessage` on receive; topic, request ID and status on emit | `describeMessage` on receive |

## Related

- [Wire envelope](wire-envelope.md)
- [Request and response](request-response.md)
- [Webviews](../webviews/README.md)
