# IPC Layer

## Why IPC

The three webviews ([[03 - Webviews]] + [[../features/14 - System Tray]]) are completely isolated from each other, they cannot communicate directly by design. This is the foundation of the security model: the Rendered side (visible to the user) must never be able to reach sensitive data in the Background side, and the tray popup must not impersonate either of them.

But the application still needs the sides to exchange data. When the user opens a password, Rendered or Tray asks Background to decrypt it. When Background syncs resources from the API, it pushes the update back. Every message passes through Rust, which validates it, decides whether to forward it, intercept it, or block it. Rust is the only bridge, and it enforces the rules at every step.

## Encryption

All IPC messages are encrypted with **AES-GCM** before reaching Tauri Core, thanks to the [[01- Isolation Pattern]]. A new key is generated at each app launch — and **per webview instance**: the tray popup's isolation iframe holds its own key, separate from the main rendered's. Messages cannot be read or tampered with in transit, even by compromised frontend code.

## Six Events (three apps × two channels)

Defined in `config.rs`. Three pairs — one per "app" webview — with a dedicated channel name in each direction.

```mermaid
flowchart LR
    RV[Rendered WebView]
    TR[Tray Popup]
    BG[Background WebView]
    RS[Rust]

    RV -- rendered-ipc-message --> RS
    RS -- rendered-ipc-forward --> RV
    TR -- tray-ipc-message --> RS
    RS -- tray-ipc-forward --> TR
    BG -- background-ipc-message --> RS
    RS -- background-ipc-forward --> BG
```

The tray popup is treated as a third independent app with its own channel pair, exactly parallel to the main rendered. This is the **only** mechanism that prevents cross-talk: in Tauri 2 the JS-side `@tauri-apps/api/event::emit()` broadcasts to every listener of the same event name regardless of which webview emits or which webview registered the listener. Distinct channel names = distinct listeners on the Rust side = no duplication.

> ⚠️ **Historical pitfall**: earlier code registered listeners with `webview.listen('rendered-ipc-message', ...)` on both the main rendered and the tray popup, on the assumption that `webview.listen` scoped the event to the registering webview. It does not — `webview.listen` filters by event *target*, not by event *source*. Under JS broadcast `emit()`, both handlers fire. This caused the login `desktopAuthenticateController` to run twice → 2nd POST stage2 returned `409 Conflict`. Fixed by the three-channel split.

## Serialization

JS and Rust are two separate runtimes — they cannot exchange objects directly. All IPC messages travel as **JSON strings**.

On the JS side, `tauriEmit('background-ipc-message', object)` looks like it sends an object, but Tauri serializes it to a JSON string under the hood before passing it to Rust. On the Rust side, `event.payload()` returns a `&str` which is then deserialized into a struct via `serde_json::from_str`.

```mermaid
flowchart LR
    A[JS Object] -- serialize --> B[JSON string] -- Tauri event --> C["Rust &str"] -- deserialize --> D[IpcMessage struct]
```

This is transparent for the developer — JS sends an object, Rust receives a struct — but the transport is always a serialized string.

## Wire Format

File: `models/ipc_message.rs`

```rust
pub struct IpcMessage {
    pub topic: String,
    pub status: Option<String>,
    pub message: Option<serde_json::Value>,    // JSON payload
    #[serde(alias = "requestId", rename = "requestId")]
    pub request_id: Option<String>,            // UUID v4 for correlation
    #[serde(rename = "withMultipleParam")]
    pub with_multiple_param: bool,
}
```

Three constructors: `new(topic, message)`, `success(request_id, message)`, `error(request_id, message)`.

## Listener Registration

File: `services/ipc_listener_service.rs`

`register_listeners(app)` is called once from `main.rs::setup` and registers three independent listeners on the Tauri app. Each listener is dedicated to one channel and produces (or consumes) on behalf of one webview.

```rust
app.listen(RENDERED_IPC_MESSAGE, |event| {
    let ipc = parse_ipc_payload(event.payload());
    rendered_service.handle(app, state, ipc, WebviewOrigin::Rendered);
});

app.listen(TRAY_IPC_MESSAGE, |event| {
    let ipc = parse_ipc_payload(event.payload());
    rendered_service.handle(app, state, ipc, WebviewOrigin::Tray);
});

app.listen(BACKGROUND_IPC_MESSAGE, |event| {
    let ipc = parse_ipc_payload(event.payload());
    background_service.handle(app, state, ipc);
});
```

`parse_ipc_payload()` returns `None` for null/empty payloads (JS sometimes emits without data).

The Rendered and Tray listeners share the same `RenderedTopicService` because they speak the exact same topic vocabulary (`ExtQuickAccess` reuses `passbolt-styleguide` topics). The only difference is the `WebviewOrigin` they pass — used both for tagging request ids and for routing intercept replies back through the right forward channel.

## Origin Tracking

When a webview emits `port.request("passbolt.users.find-logged-in-user")`, JS generates a UUID `requestId`, includes it in the message, and waits for a reply whose topic equals that requestId. On the Rust side:

1. The rendered/tray listener registers `requestId → WebviewOrigin` in `IpcState`.
2. The message is forwarded to Background.
3. Background processes and replies on `background-ipc-message` with `topic = requestId`.
4. The Background listener calls `proceed_request_id(requestId)` which returns the `WebviewOrigin` recorded in step 1.
5. `forward_to_origin(app, ipc, origin)` dispatches the reply to the right forward channel (`rendered-ipc-forward` or `tray-ipc-forward`).

Without this tag, step 4 has no way to know whether the original emitter was the main rendered or the tray popup — the requestId is an opaque UUID, and the listener that fires on `background-ipc-message` is shared. See `state/ipc_state.rs`:

```rust
pub enum WebviewOrigin { Rendered, Tray }

pub fn add_request_id(&self, id: &str, origin: WebviewOrigin);
pub fn proceed_request_id(&self, id: &str) -> Option<WebviewOrigin>;
```

The same `WebviewOrigin` is also passed to the local Rust intercepts (`passbolt.tabs.open-trusted-domain`, `passbolt.active-tab.close`, `passbolt.tray.show-main-window`, etc.) so their SUCCESS reply lands on the originator only — no broadcast.

## Forwarding Functions

File: `services/topics/handlers.rs`

### `forward_to_rendered(app, ipc)`

1. Check `navigation.is_rendered_page_loaded()`
2. If false → buffer in `ipc.push_pending_message(ipc)` (drained on RENDERED_READY)
3. If true → `tauri::async_runtime::spawn()` + `app.emit_to(RENDERED_WEBVIEW_LABEL, RENDERED_IPC_FORWARD, ipc)`

### `forward_to_tray(app, ipc)`

Mirror of `forward_to_rendered` but emits on `TRAY_IPC_FORWARD` to `TRAY_WEBVIEW_LABEL`. Used when a request originated from the tray popup. The popup is hidden by default; emits land on the popup webview's listener regardless of visibility, and `ExtQuickAccess` rehydrates state when shown.

### `forward_to_origin(app, ipc, origin)`

Dispatcher that picks `forward_to_rendered` or `forward_to_tray` from a `WebviewOrigin`. Used by:
- `handle_response_forward` (Background reply with a known requestId)
- `handle_open_getting_started`, `handle_open_trusted_domain`, `handle_active_tab_close` (Rust-local intercepts that reply directly without going through Background)
- `handle_asset_fetch` (asset payload returned to the originator)

### `forward_to_background(app, ipc)`

1. Check `navigation.is_background_page_loaded()`
2. If false → **drop with warning** (no buffer for Background — it's rare and recoverable)
3. If true → spawn async + `emit_to(BACKGROUND_WEBVIEW_LABEL, BACKGROUND_IPC_FORWARD, ipc)`

### `buffer_or_forward_to_rendered(app, state, ipc)`

Used for unsolicited Background → Rendered messages (localStorage sync):
1. Check `navigation.is_background_ready()`
2. Remap topic: `background.localstorage-update` → `rendered.localstorage-update`
3. If not ready → buffer
4. If ready → call `forward_to_rendered()`

> **Limitation**: this helper still targets only the main rendered. Broadcasts that should reach the tray popup as well (e.g. resource list updates while the popup is open) are not yet mirrored. Follow-up work — for now the popup re-fetches on every open.

### `navigate_webview(app, label, url)`

Calls `app.get_webview_window(label).navigate(url)`.

## JS Side (IPCHandler)

Files:
- `apps/rendered-webview/src/shared/IPCHandler.js`
- `apps/background-webview/src/shared/IPCHandler.js`

**Background**: singleton (`IPCHandler.getInstance()`). Listens on `background-ipc-forward`, emits on `background-ipc-message`.

**Rendered & Tray**: same class, parameterized via constructor.

```js
// Main rendered (defaults — backward compatible):
const channel = new IPCHandler();

// Tray popup (dedicated channel pair):
const channel = new IPCHandler({
  forwardEvent: 'tray-ipc-forward',
  messageEvent: 'tray-ipc-message',
});
```

Each instance runs its own `@tauri-apps/api/event::listen()` and `emit()` calls scoped to the configured event names. The popup and the main rendered never see each other's traffic.

Key methods (unchanged):
- `on(name, callback)` — persistent listener
- `once(name, callback)` — one-shot listener
- `emit(topic, [status], [message])` — fire-and-forget
- `request(topic, ...args)` — returns Promise, generates UUID requestId, registers a one-shot listener on that ID

Request concurrency: `_maxConcurrentRequests = 1`. Queued via Promise. 1-second timeout auto-releases the slot.

On init, Background emits `passbolt.background.listener-ready` to signal Rust that the event system is wired.

## Capabilities

File: `src-tauri/capabilities/`

Each webview has a dedicated capability JSON declaring which Tauri APIs it can use. The `core:event:allow-listen` and `core:event:allow-emit` permissions are scoped per `windows` array. Tauri does **not** filter on event names — only window labels — so the channel-isolation guarantee comes from the application code (one Rust listener per channel name, one JS instance per channel pair), not from the capability layer.

| Capability file | Window label | Notes |
|---|---|---|
| `rendered-webview.json` | `main`, `rendered-webview` | Includes `opener:default` for external links |
| `background-webview.json` | `background-webview` | No opener (no UI) |
| `tray-popup.json` | `tray-popup` | Mirrors rendered with opener for trusted-domain redirects |

## Debug Instrumentation

File: `services/topics/handlers.rs:19-45`

In debug builds, a `diag` module tracks:
- Sequence numbers (atomic counter)
- Timestamps (ms since start)
- Thread IDs

This is compiled out in release (`#[cfg(debug_assertions)]`).
