---
title: JavaScript IPC client
sidebar_position: 6
---

# JavaScript IPC client

This page describes `IPCHandler`, the port object the three webviews use to send and receive topics through Tauri events, and the shape of the messages it exchanges.

Each app has its own copy: `apps/background-webview/src/shared/IPCHandler.js` and `apps/rendered-webview/src/shared/IPCHandler.js`. The tray popup uses the Rendered copy, on its own channels. They expose the same API as the port of the browser extension (`on`, `once`, `emit`, `request`), so the extension controllers and the styleguide components work unchanged. What Rust does with the messages is in [IPC](../ipc/README.md).

## Channels

| | Background | Rendered | Tray popup |
|---|---|---|---|
| Sends on | `background-ipc-message` | `rendered-ipc-message` | `tray-ipc-message` |
| Listens on | `background-ipc-forward` | `rendered-ipc-forward` | `tray-ipc-forward` |
| Instance | Singleton, `IPCHandler.getInstance()` | `new IPCHandler()` in each entry point | `new IPCHandler({forwardEvent: 'tray-ipc-forward', messageEvent: 'tray-ipc-message', debugLabel: 'tray'})` in `index-tray.js` |
| On start | Emits `passbolt.background.listener-ready` | Nothing | Nothing; `index-tray.js` awaits `channel.ready`, then emits `passbolt.tray.is-ready` |
| Before a response | Flushes the storage polyfill | Nothing | Nothing |
| On storage topics | Nothing | Writes `renderedStore` first (`_handleEarlyStorageSync`) | Same as Rendered, in its own `renderedStore` |

The Rendered constructor takes an options object, `{forwardEvent, messageEvent, debugLabel}`, with the Rendered channels and `rendered` as defaults. It keeps the promise of `initListener()` as `channel.ready`, resolved once `listen()` has subscribed. Each webview needs its own pair of channels: a JS `emit()` reaches every Rust listener of its event name, so the popup and Rendered sharing `rendered-ipc-message` ran every request twice.

All use `listen` and `emit` from `@tauri-apps/api/event`. These are the only Tauri calls the isolation hook lets through, with `unlisten` and the opener.

## Message envelope

Every message is one JSON object. Rust deserialises it into `IpcMessage` (`src-tauri/src/models/ipc_message.rs`).

| Field | Type | Meaning |
|---|---|---|
| `topic` | string | The topic, such as `passbolt.resources.update-local-storage`. For a response, the request ID. |
| `requestId` | string, optional | A UUID v4 from `uuid`, set by `request()`. |
| `status` | `"SUCCESS"`, `"ERROR"` or `null` | Set on responses. |
| `message` | any | The payload. For a request, the array of arguments. |
| `withMultipleParam` | boolean, optional | Legacy: `message` is a JSON string of an argument array. |

```json title="A request from Rendered"
{
  "topic": "passbolt.secret.find-by-resource-id",
  "requestId": "6f1c2a4e-8b0d-4c3e-9f7a-1d2e3f4a5b6c",
  "message": ["8e3874ae-4b40-590b-968a-418f704b9d9a"]
}
```

```json title="The response from Background"
{
  "topic": "6f1c2a4e-8b0d-4c3e-9f7a-1d2e3f4a5b6c",
  "status": "SUCCESS",
  "message": {"password": "..."}
}
```

## API

### on

Register a listener for a topic, or for a request ID.

| Parameter | Type | Description |
|---|---|---|
| `name` | string | Topic or request ID. |
| `callback` | function | Called with the arguments described in [dispatch](#dispatch-of-an-incoming-message). |

### once

Same as `on`, but the listener is removed after its first call.

### emit

Send a message. Returns a `Promise` resolved once Tauri has taken it.

| Call | Envelope sent |
|---|---|
| `emit(topic)` | `{topic, status: null, message: null}` |
| `emit(topic, data)` | `{topic, status: null, message: data}` |
| `emit(topic, a, b, ...)` | Background: `{topic, status: null, message: [a, b, ...]}`. Rendered: only `a` is sent. |
| `emit(requestId, 'SUCCESS', result)` | `{topic: requestId, status: 'SUCCESS', message: result}` |
| `emit(requestId, 'ERROR', error)` | `{topic: requestId, status: 'ERROR', message: error}` |
| `emit(envelopeObject)` | The object as is. |

In Background, `message` is deep-copied with `JSON.parse(JSON.stringify(...))`. Class instances become plain objects, through their `toJSON` when they have one. A plain `Error` without `toJSON` loses its non-enumerable `message` and `stack` in the process. Rendered does not copy its messages.

### request

Send a topic and wait for the answer.

```js
const settings = await port.request("passbolt.organization-settings.get");
await port.request("passbolt.auth.login", passphrase);
```

| Parameter | Type | Description |
|---|---|---|
| `message` | string | The topic. |
| `...args` | any | The arguments, sent as the `message` array. |

Returns a `Promise` resolved with the response's `message` on `SUCCESS`, rejected with it on `ERROR`. Rust sends the response back on the channel of the webview that sent the request, Rendered or the tray popup.

Inside, `request()`:

1. Waits for a free slot. `_maxConcurrentRequests` is `1`: one request at a time per webview, the others queue in `_requestQueue`.
2. Creates a `requestId` with `uuidv4()` and registers a `once` listener on it.
3. Arms a 1 second timer that frees the slot if no answer came, so a lost answer cannot block the queue for good.
4. Emits `{topic, requestId, message: args}`.
5. On the answer, frees the slot and settles the promise.

:::caution
The timer only frees the slot: the promise itself has no timeout. A request whose answer never comes stays pending forever. And since a slot is freed after 1 second anyway, a slow request (an export, a large share) lets the next one start before it finished.
:::

## Dispatch of an incoming message

`_onMessage` takes `event.payload`, picks the listener key (`topic`, or `requestId` when there is no topic), and calls each listener with arguments that depend on the envelope:

| Envelope | Listener called with |
|---|---|
| `requestId` and `status` | `(status, message)` |
| `requestId`, `message` is an array | `(requestId, ...message)` |
| `requestId`, `withMultipleParam` | `(requestId, ...JSON.parse(message))` |
| `requestId`, other `message` | `(requestId, message)` |
| `status`, no `requestId` | `(status, message)` |
| neither | `(...message)` if an array, else `(message)` |

So a Background handler registered with `port.on('passbolt.tags.update', (requestId, tagDto) => ...)` receives the request ID first, then the arguments Rendered passed to `request()`. And a response, whose topic is the request ID, reaches the `once` listener `request()` set up as `(status, result)`.

## Logging without secrets

Both copies log each incoming message with `console.log`, with `describeMessage` in place of the content. The Rendered copy also logs each emit (topic, request ID, status), labelled with its `debugLabel`:

```js
console.log('[Background IPC] Received event:', eventName, 'message:', describeMessage(eventData.message), ...);
console.log(`[IPC ${this._debugLabel}] <<< receive`, eventName, ..., 'message:', describeMessage(eventData.message));
```

`describeMessage` prints only the shape and size: `string(12)`, `array(3)`, `object(5 keys)`, or `response(status 200, body 5120B)` for a fetch result. Messages can carry a passphrase, a private key or decrypted secrets, and the console of a debug build is easy to copy.

These lines use `console.log`, not the `Logger` of `src/shared/Logger.js`. The only `Logger` call is the warning of the Background `emit()` when it gets invalid arguments. See [Error handling and logging](../architecture/error-handling-and-logging.md#javascript).

## Life cycle

- `initListener()` runs in the constructor. It awaits `listen(...)`, keeps the `unlisten` function and registers a `beforeunload` handler that calls `destroy()`. Without it, the Tauri listener of the old page would leak at each mode change and duplicate handlers.
- Background then emits `passbolt.background.listener-ready`. Rust answers by sending the account kit (`passbolt.account.set-current`) when the keyring holds an account.
- `destroy()` calls `unlisten`, resets `_globalUnlisten`, and clears `_listeners`, `_eventListeners`, `_pendingRequestIds` and `_requestQueue`.

## Related

- [Storage sync](storage-sync.md): the storage topics and the flush before responses.
- [Background webview](background-webview.md): how the port becomes the extension's `worker.port`.
- [Rendered webview](rendered-webview.md): how the port reaches the styleguide components.
- [Tray popup webview](tray-webview.md): the port on the tray channels.
- [IPC](../ipc/README.md): request ID tracking, whitelists and buffering in Rust.
