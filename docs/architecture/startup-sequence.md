---
title: Startup sequence
sidebar_position: 4
---

# Startup sequence

This page follows the application from `main()` to the moment the system tray is up and the three webviews are ready and know about each other.

## 1. Build the Tauri application

`main()` in `src-tauri/src/main.rs` runs these steps, in order:

| Step | Code | Effect |
|---|---|---|
| Logger | `env_logger::init()` | Reads `RUST_LOG`, in every build. See [Error handling and logging](error-handling-and-logging.md). |
| Context | `tauri::generate_context!()` | Loads `tauri.conf.json`, the capabilities and the isolation application. |
| Isolation schema | `context.pattern()` | If the pattern is `tauri::Pattern::Isolation`, keeps its `schema` (for example `isolation-870dae28-...`), needed later for the CSP `frame-src`. |
| Protocol service | `ProtocolService::new(isolation_schema.clone())` | Created before the builder and moved into the protocol closure. |
| Plugin | `.plugin(tauri_plugin_opener::init())` | Opens the allowed external links in the system browser. |
| State | `.manage(AppState::default())` | Creates the state, including three random UUIDs (Rendered, Background, tray popup) and the shared `reqwest::Client`. |
| Command | `.invoke_handler(generate_handler![debug_ping])` | A test command returning `"pong"`. The isolation hook does not allow it, so the webviews cannot call it. |
| Protocol | `.register_asynchronous_uri_scheme_protocol("passbolt", ...)` | Each request is answered by `protocol_service.handle_request(&url, &state)`. |
| Setup | `.setup(...)` | See the next steps. |
| Run | `.run(context)` | Enters the event loop; an error aborts with `error while running tauri application`. |

## 2. Set up the tray and the listeners

The `setup` closure first stores the isolation schema in `state.navigation`, then:

1. Calls `tray_service::init()`, which builds the tray icon and its menu (**Open Passbolt**, **Lock**, **Quit**). A failure is logged as `[Setup] Tray init failed` and the app continues without a tray.
2. Calls `ipc_listener_service::register_listeners()`, which registers one `app.listen()` for each of `rendered-ipc-message`, `tray-ipc-message` and `background-ipc-message`. They are registered once, here, and not per webview: a JS `emit()` reaches every listener of its event name, and one listener per webview ran each handler twice.

See [Webview lifecycle and navigation](webview-lifecycle.md#the-system-tray).

## 3. Choose the first mode

`setup` then calls `determine_initial_mode()`:

```rust title="src-tauri/src/main.rs"
let keyring = KeyringService::default();
let state = app.state::<AppState>();
let mode = if let Some(metadata) = keyring.get_account_metadata() {
    state.credentials.set_metadata(metadata.clone());
    state.navigation.set_trusted_domain(metadata.domain.clone());
    // Also cache secret to avoid a second keyring prompt
    if let Some(secret) = keyring.get_account_secret() {
        state.credentials.set_secret(secret);
    }
    AppMode::Auth
} else {
    AppMode::Import
};
```

- An account in the keyring means **auth** mode, with the trusted domain set and both keyring entries cached in `CredentialCache`.
- No account means **import** mode.

The keyring is read once here; on macOS, this is when the Keychain may ask the user for access.

## 4. Create the webviews

`setup` reads the three UUIDs, then spawns one task on `tauri::async_runtime` and returns at once, so the event loop starts without waiting for the webviews. The task runs:

1. `webview_service::create_webviews(&app_handle, &mode, &rv_uuid, &bg_uuid)`: the Rendered webview, then the Background webview. A failure is logged as `[Setup] Failed to create webviews`.
2. `webview_service::create_tray_popup(&app_handle, &tray_uuid)`: the hidden quick access popup, always on `index-tray.html`. A failure is logged as `[Setup] Failed to create tray popup`.

For each webview:

1. Build the URL `passbolt://UUID.passbolt.localhost/apps/WEBVIEW/index-MODE.html` with `build_webview_url()`. The popup uses the `rendered-webview` folder and the `tray` mode.
2. Build a `WebviewWindow` with `visible(false)` and `devtools(cfg!(debug_assertions))`. Rendered and Background also get their `on_navigation`, `on_new_window` and `on_page_load` handlers.
3. Harden it with `webview_security::harden()`.
4. Attach the window event handler: hide on close or minimize for Rendered, hide on blur for the popup (release builds).
5. In debug builds, open the devtools.
6. Show the Rendered window. Background and the popup stay hidden.

Details are on [Webview lifecycle and navigation](webview-lifecycle.md).

## 5. Load the pages

Each webview requests its `index-MODE.html` from the `passbolt://` handler, which generates the page with its CSP, then the JS bundle, the stylesheet manager (Rendered and the popup), themes, fonts and images. See [The passbolt:// protocol](protocol-and-content-serving.md).

`on_page_load` sets `rendered_page_loaded` or `background_page_loaded` to `false` when a page starts and to `true` when it finishes. Rust does not emit to Rendered or Background while its page is not loaded. The popup has no page-loaded flag.

## 6. Ready handshake

The webviews announce themselves, and Rust tells each one when Background is ready.

```mermaid
sequenceDiagram
  autonumber
  participant Main as main.rs setup
  participant WS as webview_service
  participant RV as Rendered webview
  participant Rust as Rust topic services
  participant BG as Background webview
  participant TR as Tray popup

  Main->>Main: tray_service init, register_listeners
  Main->>Main: determine_initial_mode from the keyring
  Main->>WS: spawn create_webviews, create_tray_popup
  WS->>RV: build hidden, harden, show
  WS->>BG: build hidden, harden
  WS->>TR: build hidden, harden
  BG->>Rust: passbolt.background.listener-ready
  Rust->>BG: passbolt.account.set-current with requestId
  BG->>BG: store account, Config.init
  BG->>Rust: passbolt.background.is-ready
  Rust->>Rust: background_ready = true, resolve SAVE_ACCOUNT, deliver passphrase if cached
  RV->>Rust: passbolt.rendered.is-ready
  Rust->>Rust: rendered_ready = true, drain pending_messages
  Rust->>RV: passbolt.background.is-ready
  Rust->>BG: passbolt.rendered.is-ready
  TR->>Rust: passbolt.tray.is-ready
  Rust->>Rust: tray_ready = true, drain pending_messages_tray
  Rust->>TR: passbolt.background.is-ready
```

| Signal | Sender | When | Rust handler |
|---|---|---|---|
| `passbolt.background.listener-ready` | Background `IPCHandler.initListener()` | As soon as it listens on `background-ipc-forward`, in every mode | `handle_listener_ready` calls `auth_service::send_account_kit()`, which sends `passbolt.account.set-current` if an account exists |
| `passbolt.background.is-ready` | Background `DesktopSetAccountController` (auth) or `MainWorkspace.listenToEvents()` (workspace) | After the account is stored or every listener is registered | `handle_background_ready` |
| `passbolt.rendered.is-ready` | `AppAuthentication`, `AppImport`, `RenderedWebview` | When the React application mounts, or when the first `resources` arrive | `handle_rendered_ready` |
| `passbolt.tray.is-ready` | `index-tray.js` | When its listener on `tray-ipc-forward` is subscribed | `handle_tray_ready` |

The handshake between Rendered and Background is bilateral: whichever of `handle_background_ready` and `handle_rendered_ready` runs second sees both flags set and sends `passbolt.background.is-ready` to Rendered and `passbolt.rendered.is-ready` to Background. Background answers `passbolt.rendered.is-ready` with `DesktopRenderedIsReadyController`, which refreshes the CSRF token.

The popup only waits for Background: `handle_tray_ready` sends it `passbolt.background.is-ready` if Background is already ready, and `handle_background_ready` sends it if the popup was ready first. The popup mounts `ExtQuickAccess` only then. See [Tray popup webview](../webviews/tray-webview.md).

:::note
In import mode, `MainImport` never sends `passbolt.background.is-ready`, and no account kit exists, so the handshake does not complete. The import screens do not wait for it: they only send requests to Background. The tray popup does wait, so it stays empty until an account exists.
:::

Messages Background sends to Rendered before both sides are ready are buffered in `IpcState.pending_messages` and replayed by `handle_rendered_ready`; the storage messages are also kept for the popup in `pending_messages_tray`. See [Webview lifecycle and navigation](webview-lifecycle.md).

## Next steps

- [Modes](modes.md)
- [Account lifecycle](account-lifecycle.md)
- [IPC](../ipc/README.md)
