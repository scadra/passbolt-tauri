---
title: Storage sync
sidebar_position: 5
---

# Storage sync

This page explains how the data Background stores reaches the Rendered webview, why it flows one way only, and how `_passbolt_data` survives a mode change.

## Why the two webviews share storage

In the browser extension, the React apps read the extension's local storage directly: the resources list, the folders, the users, the account settings. In the desktop app, Rendered has no access to Background's storage: the two webviews are separate origins. So Background pushes a copy of each write to Rendered, and Rendered reads its copy.

The flow is one way. Rendered never writes back: its `storage.local.set` only changes its own copy.

```mermaid
sequenceDiagram
  participant EXT as Extension code in Background
  participant SP as storagePolyfill
  participant Rust
  participant IPC as Rendered IPCHandler
  participant RS as renderedStore and sessionStorage
  participant UI as React contexts
  EXT->>SP: chrome.storage.local.set resources
  SP->>SP: Map.set, queue update, reset 50 ms timer
  SP->>Rust: passbolt.background.localstorage-update with key and value
  Rust->>Rust: remap to passbolt.rendered.localstorage-update
  alt Background or Rendered not ready
    Rust->>Rust: push to pending_messages
  else both ready
    Rust->>IPC: rendered-ipc-forward
  end
  IPC->>RS: _handleEarlyStorageSync
  IPC->>UI: window storage event with key and newValue
  UI->>RS: storage.local.get key
```

## 1. Background writes

`chrome.storage.local.set({key: value})` in `apps/background-webview/src/polyfill/storagePolyfill.js`:

1. Serialises the value with `JSON.stringify` and stores it in the module-level `memoryStore` `Map`.
2. If the key is `_passbolt_data`, also writes it to `sessionStorage`.
3. Queues `{key, value}` in `_pendingUpdates`, replacing any queued value for the same key.
4. Restarts a 50 ms timer. When it fires, `_flush()` emits one `passbolt.background.localstorage-update` per queued key on `background-ipc-message`.

`remove(key)` and `clear()` are not debounced: they emit `passbolt.background.localstorage-delete` (with the key) and `passbolt.background.localstorage-clear` at once.

### Updates before responses

A Rendered request often makes Background write to storage and then answer. With the debounce, the answer could reach Rendered before the data it refers to. `IPCHandler.emit` prevents this: when the message has a `status` (`SUCCESS` or `ERROR`), it first awaits `chrome.storage.local._flush()`.

```js title="apps/background-webview/src/shared/IPCHandler.js"
if (ipc.status) {
  await window.chrome?.storage?.local?._flush?.();
}
await tauriEmit('background-ipc-message', ipc);
```

## 2. Rust buffers and renames

Rust handles the three topics in `BackgroundTopicService` with `handlers::buffer_or_forward_to_rendered`:

- It renames the topic with `remap_topic_for_rendered`: `passbolt.background.localstorage-*` becomes `passbolt.rendered.localstorage-*`. The constants are in `src-tauri/src/topics/locale_storage_topics.rs`.
- If Background has not announced `passbolt.background.is-ready`, or the Rendered page is still loading, the message goes to `pending_messages`.
- `passbolt.rendered.is-ready` from Rendered drains the buffer in order.

The buffer is what makes `publishAccountData()` work in workspace mode: Background re-writes `_passbolt_data` while Rendered is still on its way, and Rust delivers it once Rendered is listening. The details are in [IPC](../ipc/README.md).

## 3. Rendered stores the copy

`apps/rendered-webview/src/shared/IPCHandler.js` writes the copy as soon as a message arrives, before it looks for listeners. This is `_handleEarlyStorageSync`, and it works even if no React component has mounted yet.

| Topic | Action |
|---|---|
| `passbolt.rendered.localstorage-update` | `renderedStore.set(key, value)`. If `key` is `_passbolt_data`, also `sessionStorage.setItem`. Dispatches a `storage` `Event` on `window` with `key` and `newValue`. |
| `passbolt.rendered.localstorage-delete` | `renderedStore.delete(key)`. Dispatches a `storage` event with `newValue` set to `null`. |
| `passbolt.rendered.localstorage-clear` | `renderedStore.clear()`. No event, and `sessionStorage` is left as is. |

`renderedStore` is a module-level `Map` exported by `IPCHandler.js`. Values stay as the JSON strings Background sent.

Then the regular listeners run. `RenderedWebview` (the wrapper component of every app) listens to the same three topics. On an update it dispatches a second event, a real `StorageEvent`, for the React components. The first update of the `resources` key also makes it call `passbolt.rendered.is-ready` once. Its clear and delete handlers do nothing: the early sync already did the work.

## 4. React reads through `WebviewStorage`

The entry points pass `new WebviewStorage().storage` to the apps as the `storage` prop. The styleguide contexts use it as they would use `browser.storage` in the extension.

| Member | Behaviour |
|---|---|
| `local.get(key)` | First key of an array, or the key. Reads `renderedStore`, then `sessionStorage`. Parses JSON, or returns the raw string if parsing fails. Resolves `{[key]: value}`, with `null` when missing. |
| `local.set(key, value)` | Writes `JSON.stringify(value)` to `renderedStore` and notifies its own listeners. Never reaches Background. |
| `local.remove(key)`, `local.clear()` | Change `renderedStore` and notify its own listeners. |
| `onChanged.addListener(callback)` | Adds a listener and, the first time, one `storage` listener on `window`. Each event becomes `{[key]: {newValue}}` with the parsed value. Events with a `null` key are ignored. |
| `onChanged.removeListener(callback)` | Removes it, and removes the `window` listener when none is left. |

Styleguide contexts subscribe with `onChanged` and use `newValue`: `ExtAppContext` for `resources`, `folders`, `users` and `_passbolt_data`, and `RoleContext`, `ResourceTypesLocalStorageContext` and `MetadataTypesSettingsLocalStorageContext` for their own keys. Each `storage` event reaches them twice (once from the early sync, once from `RenderedWebview`), so a handler runs twice per update.

## How `_passbolt_data` survives navigation

`_passbolt_data` holds the extension configuration and the account: domain, user, security token, theme, locale. Every mode change reloads both pages, and both `Map` stores are lost. `sessionStorage` is not: it belongs to the webview and its origin, and each webview keeps its UUID host for the whole run.

| Webview | Written to `sessionStorage` by | Read from `sessionStorage` by |
|---|---|---|
| Background | `storagePolyfill` `set` | `storagePolyfill` `get`, as a fallback after the `Map` |
| Rendered | `IPCHandler._handleEarlyStorageSync` | `WebviewStorage.getStorage`, as a fallback; `src/js/Stylesheet.js`, which runs before React and reads only `sessionStorage` |

This is how `AppAuthentication` can read the user settings and `Stylesheet.js` can pick the theme as soon as the page loads, and how `MainWorkspace` finds the account configured by `MainAuth`.

:::note
If the copy is lost anyway, the workspace recovers it. Background asks Rust for the account kit (`ensureWorkspaceAccount`) and re-publishes `_passbolt_data` (`publishAccountData`). Rendered's `AppWorkspace` waits for `_passbolt_data` before mounting, and says `passbolt.rendered.is-ready` early so that Rust delivers the buffered copy.
:::

## Other storages in Background

The Background page also uses the browser's own `localStorage`, which is not synced:

- `MainImport` clears it.
- `MainAuth` clears it when the account arrives, keeping the `resourceGridUserSetting-*` keys.
- `InitPassboltDataLocalStorageService` writes `_passbolt_data` as `{}` there before adding the account.

`chrome.storage.session`, where the extension keeps the passphrase, is in memory and never synced: see [Background polyfills](background-polyfills.md).

## Related

- [Background polyfills](background-polyfills.md): the full `chrome.storage.local` contract.
- [Rendered webview](rendered-webview.md): which components wait for which key.
- [JavaScript IPC client](ipc-client.md): message dispatch on both sides.
- [IPC](../ipc/README.md): `pending_messages` and the ready handshake.
