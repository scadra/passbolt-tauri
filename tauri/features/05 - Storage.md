# Storage

The two webviews are isolated OS processes with no shared JS heap and no shared browser storage. Every piece of state that needs to cross the boundary goes through Rust via IPC. This document describes each storage layer, what it holds, and how changes propagate.

Sources: `apps/background-webview/src/polyfill/storagePolyfill.js`, `apps/rendered-webview/src/shared/IPCHandler.js`, `apps/rendered-webview/src/shared/WebviewStorage.js`, `src-tauri/src/topics/locale_storage_topics.rs`

---

## Storage layers

### Background — memoryStore (`chrome.storage.local`)

The browser extension API `chrome.storage.local` does not exist in a native webview. The Background webview provides a polyfill backed by a plain in-memory `Map`:

```javascript
const memoryStore = new Map();
```

No size quota. No disk write. Data lives only for the lifetime of the JS context.

The only key that also gets written to `sessionStorage` is `_passbolt_data` — this is the account/vault initialization blob that must survive Background webview reloads (auth → workspace navigation destroys the JS context but keeps the webview alive; `sessionStorage` survives that).

### Background — sessionStorage

Used exclusively as a persistence layer for `_passbolt_data` across intra-webview navigations. On reload, `memoryStore` is rebuilt from `sessionStorage` before any other initialization runs. Cleared when the webview is closed or the app restarts.

### Rendered — renderedStore

The Rendered webview has no direct access to Background storage. It maintains its own in-memory `Map` called `renderedStore` (module-level export in `WebviewStorage.js`), populated entirely by IPC messages from Background via Rust.

React components read from it via `WebviewStorage.local.get(key)`. They do not call `localStorage` or `sessionStorage` directly for synchronized data.

### Rendered — sessionStorage

`_passbolt_data` is written here as a fallback, mirroring what Background sends. Used for recovery if the Rendered webview navigates before Background has sent its storage sync messages.

### Rust — CredentialCache

Holds `AccountMetadata` and `AccountSecret` read from the OS keyring. Not involved in the localStorage sync flow — this is the credential layer, not the app-state layer. See [[07 - Credential Storage]].

---

## Cross-webview sync

When Background writes to `chrome.storage.local`, the polyfill emits an IPC message to Rust. Rust remaps the topic and forwards it to Rendered.

```
Background: chrome.storage.local.set(key, value)
    ↓
background-ipc-message  {topic: passbolt.background.localstorage-update, key, value}
    ↓
Rust: BackgroundTopicService → remap_topic_for_rendered() → buffer_or_forward_to_rendered()
    ↓
rendered-ipc-forward  {topic: passbolt.rendered.localstorage-update, key, value}
    ↓
Rendered: IPCHandler._handleEarlyStorageSync()
    → write to renderedStore
    → write _passbolt_data to sessionStorage (if applicable)
    → dispatch native StorageEvent for React listeners
```

### Topics

| Background emits | Rendered receives | Trigger |
|---|---|---|
| `passbolt.background.localstorage-update` | `passbolt.rendered.localstorage-update` | `set()` |
| `passbolt.background.localstorage-delete` | `passbolt.rendered.localstorage-delete` | `remove()` |
| `passbolt.background.localstorage-clear` | `passbolt.rendered.localstorage-clear` | `clear()` |

Rust remaps the `background.*` prefix to `rendered.*` and buffers the message if Rendered is not yet loaded. Once Rendered signals ready, buffered messages are replayed in order.

### Early sync

`_handleEarlyStorageSync()` runs **before** listener callbacks dispatch. This ensures `renderedStore` is always up to date when a React component mounts and calls `WebviewStorage.local.get()`, even if the storage sync message arrived before the component registered its listener.

### Write debouncing

Rapid successive `set()` calls are accumulated in a 50ms debounce window. Only the latest value per key is sent. The flush is forced synchronously before Background sends any IPC response, so Rendered always receives the storage update before the response it was waiting for.

---
