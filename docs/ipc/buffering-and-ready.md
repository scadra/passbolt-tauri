---
title: Buffering and the ready handshake
sidebar_position: 7
---

# Buffering and the ready handshake

This page explains how Rust avoids sending messages to a webview that cannot receive them: the readiness flags, the message buffers for Rendered and for the tray, and the handshakes that tell each webview Background is up.

## Why it is needed

The webviews load asynchronously. Rendered and Background reload on every mode change (import, auth, workspace); the tray popup loads at startup and reloads when the workspace opens. Background starts writing its storage, and therefore sending `passbolt.background.localstorage-update`, before the React app of Rendered or of the tray has registered its listeners. A message emitted to a page that is loading is lost, and on macOS an emit into a WKWebView that is navigating can block the main thread.

## The flags

They live in `NavigationState` (`src-tauri/src/state/navigation_state.rs`), each in its own `RwLock<bool>` (the poison-free wrapper of `src-tauri/src/utils/sync.rs`).

| Flag | Set to `true` | Set to `false` | Means |
|---|---|---|---|
| `rendered_page_loaded` | `on_page_load` `Finished` of Rendered (`handle_rendered_page_load` in `webview_service.rs`) | `on_page_load` `Started`, `reset_ready_flags` | The Rendered page is loaded; emitting into it is safe. |
| `background_page_loaded` | `on_page_load` `Finished` of Background (`handle_background_page_load`) | `on_page_load` `Started`, `reset_ready_flags` | Same for Background. |
| `rendered_ready` | `handle_rendered_ready` | `reset_ready_flags` | The React app of Rendered has mounted and listens. |
| `background_ready` | `handle_background_ready` | `reset_ready_flags` | Background has its account and its listeners. |
| `tray_ready` | `handle_tray_ready` | `reset_ready_flags` | The tray popup listens on `tray-ipc-forward`. |

The tray popup has no page loaded flag: `create_tray_popup` registers no `on_page_load` handler.

`AppState::reset_for_navigation` calls `navigation.reset_ready_flags()` (which resets the five flags and `mfa_active`), `ipc.clear_pending_messages()` and `ipc.clear_pending_messages_tray()`. It runs before every navigation: `navigate_both_webviews`, `redirect_to_workspace`, `rollback_import`.

:::note
`tray_ready` goes back to `true` only when the tray popup sends `passbolt.tray.is-ready` again, which it does when it loads: at startup and when `redirect_to_workspace` reloads it. After a logout or a reload into the auth mode, the tray popup is not reloaded, so its storage updates wait in `pending_messages_tray` until the next workspace transition clears that buffer.
:::

## The buffer for Rendered

`IpcState::pending_messages` is a `Vec<IpcMessage>`. Messages enter it in two cases:

1. `buffer_or_forward_to_rendered` finds `background_ready` false. This covers the storage sync, the progress events, the vault writes relayed to the UI, `passbolt.auth.after-logout` and the prompts of Background.
2. `forward_to_rendered` finds `rendered_page_loaded` false. This covers every message to Rendered, responses included.

The buffer is emptied in one place, `handle_rendered_ready`, which replays each message through `forward_to_rendered` in order. It is cleared without delivery on every mode transition.

## The buffer for the tray

`IpcState::pending_messages_tray` holds storage sync messages only (`is_localstorage_sync_topic`). `buffer_or_forward_to_rendered` pushes a copy there when `background_ready` is false, or when it is true but `tray_ready` is false.

`handle_tray_ready` empties it through `forward_to_tray`. Responses to the tray and the answers of Rust go through `forward_to_tray`, which does not buffer: they are emitted at once.

:::caution
There is no buffer towards Background. `forward_to_background` drops a message with `Background page not loaded, dropping` when the Background page is loading. The comment in `handlers.rs` notes this is rare but possible during mode transitions.
:::

## The handshake of Rendered and Background

Each webview announces itself, and Rust tells both sides once both are ready. The topics:

| Topic | From | Sent when |
|---|---|---|
| `passbolt.background.listener-ready` | Background `IPCHandler.initListener` | As soon as Background listens on `background-ipc-forward`, in every mode. |
| `passbolt.background.is-ready` | Background | Auth mode: `DesktopSetAccountController.exec` after the account is set. Workspace mode: `MainWorkspace.listenToEvents` after every event group listens. Not sent in the import mode. |
| `passbolt.rendered.is-ready` | Rendered | `AppImport.listen` (`port.request`); `AppAuthentication.listen` on mount (`port.emit`); `RenderedWebview` on the first `resources` storage update (`port.request`), which is how the workspace announces itself. |

Both `handle_background_ready` and `handle_rendered_ready` send the same handshake: if the other side is ready too, Rust sends `passbolt.background.is-ready` to Rendered and `passbolt.rendered.is-ready` to Background, each with a fresh, unregistered request ID. Whichever webview is ready last triggers it, so the handshake can be sent more than once in a mode when Rendered announces itself twice.

```mermaid
sequenceDiagram
  participant BG as Background
  participant R as Rust
  participant RV as Rendered
  BG->>R: passbolt.background.listener-ready
  R->>BG: passbolt.account.set-current, account kit
  BG->>R: passbolt.background.localstorage-update
  R->>R: background_ready false, buffered
  RV->>R: passbolt.rendered.is-ready
  R->>R: rendered_ready = true, drain buffer
  R->>RV: buffered storage updates
  BG->>R: passbolt.background.is-ready
  R->>R: background_ready = true
  R->>RV: passbolt.background.is-ready
  R->>BG: passbolt.rendered.is-ready
```

What each side does with the handshake:

- `AppAuthentication` listens for `passbolt.background.is-ready` and then loads the site settings, the version and the locale.
- Background (`DesktopEvents`) listens for `passbolt.rendered.is-ready` and runs `DesktopRenderedIsReadyController`, which refreshes the CSRF token. Its `SUCCESS` reply on the unregistered request ID is dropped by Rust.

## The handshake of the tray

The tray popup must not mount `ExtQuickAccess` before Background listens: the constructor of `ExtQuickAccess` sends requests at once (`getAccount`, then those of its context providers), and a request that reaches Background before its listener exists gets no answer. `main` in `apps/rendered-webview/index-tray.js`:

1. Creates its `IPCHandler` on `tray-ipc-forward` and `tray-ipc-message`, and awaits `channel.ready`, so that the drain Rust sends next cannot arrive before the listener exists.
2. Registers `channel.once("passbolt.background.is-ready", ...)` before it emits anything.
3. Emits `passbolt.tray.is-ready`.
4. Awaits `passbolt.background.is-ready`, then renders `ExtQuickAccess` with `detached={true}`.

```mermaid
sequenceDiagram
  participant TR as Tray popup
  participant R as Rust
  participant BG as Background
  TR->>R: passbolt.tray.is-ready
  R->>R: tray_ready = true
  R->>TR: buffered storage updates
  alt Background already ready
    R->>TR: passbolt.background.is-ready
  else Background not ready yet
    BG->>R: passbolt.background.is-ready
    R->>TR: passbolt.background.is-ready
  end
  TR->>TR: mount ExtQuickAccess
```

`handle_tray_ready` (`tray_handlers.rs`) covers the first case, `handle_background_ready` the second. The tray does not take part in the bilateral handshake: Background never receives a ready topic from it.

## `handle_background_ready` in full

`src-tauri/src/services/topics/background_handlers.rs`, in order:

1. `state.navigation.set_background_ready(true)`.
2. `take_pending_request_by_topic("passbolt.background.save-account")`: when an account import is waiting, send `IpcMessage::success(request_id, None)` to Rendered.
3. `auth_service::deliver_cached_passphrase`: when `AuthState` holds a passphrase (after login or MFA), take it (still wrapped in `Zeroizing`), send `passbolt.background.store-passphrase` with a fresh request ID to Background, and navigate Rendered to the current mode.
4. When `rendered_ready` is true, send the bilateral handshake.
5. When `tray_ready` is true, send `passbolt.background.is-ready` to the tray.

## `handle_rendered_ready` in full

`src-tauri/src/services/topics/rendered_handlers.rs`, in order:

1. `state.navigation.set_rendered_ready(true)`.
2. `drain_pending_messages()`, each message sent with `forward_to_rendered`.
3. When `background_ready` is true, send the bilateral handshake.

## `handle_tray_ready` in full

`src-tauri/src/services/topics/tray_handlers.rs`, in order:

1. `state.navigation.set_tray_ready(true)`.
2. `drain_pending_messages_tray()`, each message sent with `forward_to_tray`.
3. When `background_ready` is true, send `passbolt.background.is-ready` to the tray.

## The login to workspace transition

The handshake also drives the switch from the auth mode to the workspace. Rust navigates Background first, and Rendered only once the new Background is ready.

```mermaid
sequenceDiagram
  participant BGA as Background, auth
  participant R as Rust
  participant BGW as Background, workspace
  participant RV as Rendered
  participant TR as Tray popup
  BGA->>R: passbolt.auth.after-login, passphrase
  R->>R: cache passphrase in AuthState, reset_for_navigation, mode Workspace
  R->>BGW: navigate Background to index-workspace.html
  R->>TR: reload index-tray.html
  BGW->>R: passbolt.background.listener-ready
  R->>BGW: passbolt.account.set-current
  TR->>R: passbolt.tray.is-ready
  BGW->>R: passbolt.background.is-ready
  R->>BGW: passbolt.background.store-passphrase
  R->>RV: navigate Rendered to index-workspace.html
  R->>TR: passbolt.background.is-ready
  RV->>R: passbolt.rendered.is-ready
  R->>RV: buffered messages, then the handshake
```

`redirect_to_workspace` reloads the tray popup because `ExtQuickAccess` decides between the login screen and the home screen once, when it mounts.

The workspace Background does not listen for `passbolt.account.set-current`: Rust still sends the kit when the listener is ready, and nobody answers it. The workspace reads the account from `_passbolt_data`, which the storage polyfill of Background also keeps in `sessionStorage`, so it survives the navigation from the auth page to the workspace page.

## The storage sync

The three `passbolt.background.localstorage-*` topics keep a copy of the storage of Background in Rendered and in the tray:

1. The storage polyfill of Background (`apps/background-webview/src/polyfill/storagePolyfill.js`) batches writes for 50 ms, keeps the latest value per key, and emits one `passbolt.background.localstorage-update` per key with `{key, value}`, with the Tauri `emit` directly. `remove` emits `passbolt.background.localstorage-delete` with the key, `clear` emits `passbolt.background.localstorage-clear`.
2. Before it emits a response, Background's `IPCHandler.emit` calls `chrome.storage.local._flush()`, so the storage updates leave Background before the response that depends on them.
3. Rust renames them `passbolt.rendered.localstorage-*` and relays them to Rendered and to the tray.
4. The Rendered `IPCHandler._handleEarlyStorageSync`, in both Rendered and the tray, writes them into `renderedStore` (a `Map`) before any listener runs, copies `_passbolt_data` to `sessionStorage`, and dispatches a `storage` event. `WebviewStorage` reads from `renderedStore`, then from `sessionStorage`.

Rust emits each message in its own task, so the order of step 2 is not guaranteed on arrival. See [Background to Rendered](background-to-rendered.md).

## Related

- [Background to Rendered](background-to-rendered.md)
- [JS IPC API](js-ipc-api.md)
- [Webviews](../webviews/README.md)
- [Architecture](../architecture/README.md)
