---
title: Known limitations and hardening ideas
sidebar_position: 13
---

# Known limitations and hardening ideas

Review the gaps visible in the current code, each with where it comes from and a way to close it.

Every item below is grounded in the code of this repository or of the dependencies it pins. None of them is a confirmed exploit; treat them as a review checklist. Items closed since the previous review are listed at the end.

## IPC sender separation

### Any webview can emit on another webview's channel

`ipc_listener_service::register_listeners` registers one handler per event name with `app.listen()`, and takes the channel name as the sender: `rendered-ipc-message` is Rendered, `tray-ipc-message` is the tray popup, `background-ipc-message` is Background. In Tauri 2.10.3:

- the JavaScript `emit()` calls the `plugin:event|emit` command, which emits the event with no sender attached;
- `app.listen()` handlers receive every event of their name, whichever webview emitted it;
- the isolation hook lets every webview emit and listen on all six channel names;
- the `windows` objects attached to `core:event:allow-emit` and `allow-listen` in the capabilities are not read by these commands.

So a script in Rendered or in the tray popup could send a reserved topic (`passbolt.background.save-account`, `passbolt.background.rotate-private-key`, `passbolt.http.fetch`, `passbolt.auth.after-login`...) on `background-ipc-message` and be handled as Background, around `AllowedTopics::is_allowed_from_rendered`. The comment at the end of `src/isolation/index.js` still says that per-webview `webview.listen()` prevents this; the code no longer uses it.

### JavaScript listeners receive targeted events

`@tauri-apps/api/event`'s `listen()` registers with target `{ kind: 'Any' }` unless told otherwise, and neither `IPCHandler.js` passes a target. In Tauri 2.10.3, a handler whose target is `Any` matches every `emit_to`, in whichever webview it was registered. A listener on `background-ipc-forward` in Rendered or the popup would then also receive what Rust sends to Background, including `passbolt.account.set-current` and `passbolt.background.store-passphrase`.

### Routing by topic name only

Once a message passes the whitelist, `RenderedTopicService` routes it by topic, whatever the channel: Rendered can send `passbolt.tray.hide-popup` or `passbolt.quickaccess.update-window-height`, and the tray popup can send `passbolt.rendered.is-ready` (which drains the Rendered buffer) or `passbolt.tab.reload` (which reloads both main webviews). Only the answer to a Background prompt checks the origin.

:::caution
The first two points come from reading the Tauri 2.10.3 sources (`src/event/plugin.rs`, `src/event/listener.rs`, `src/manager/mod.rs`). Confirm them with an end-to-end test before acting on them. The tests in `src-tauri/tests/services/ipc_listener_service.rs` only cover payload parsing.
:::

Ideas to close them:

- Carry the sender from a source Tauri authenticates: a `#[tauri::command]` that takes a `tauri::Webview` parameter knows its caller's label, unlike an event.
- In each `IPCHandler.js`, listen with an explicit target (`{ target: { kind: 'WebviewWindow', label } }`), and in Rust check the label rather than trusting the event name.
- Remove the other webviews' channel names from what the isolation hook allows, if a per-webview hook or per-window capability can express it.
- Check the origin in the handlers of webview-specific topics (`passbolt.rendered.is-ready`, `passbolt.tray.*`).

## The tray popup

| Gap | Where | Idea |
|---|---|---|
| The popup has no `on_navigation` guard, no `on_new_window` handler and no page load tracking: Rust does not hold it to its origin, and new window requests get the platform default | `webview_service::create_tray_popup` | Add the same guard as Rendered and deny new windows |
| The popup has the full topic rights of Rendered: any workspace request can come from it | `ipc_listener_service::register_tray_listener` | Give the tray channel its own, smaller whitelist (quick access topics only) |
| **Lock** only navigates the main webviews to auth mode and empties the cookie jar: it sends no logout to the server, whose session stays valid until it expires | `tray_service::handle_menu_event`, `auth_service::logout` | Ask Background to log out first, as the sign-out button does |
| Neither **Lock** nor a logout reloads the popup: its React state, and any secret it shows, stays in memory; `tray_ready` is reset to false, so storage sync messages for the popup pile up in `pending_messages_tray` until the next `redirect_to_workspace` | `navigate_both_webviews`, `reset_ready_flags` | Reload the popup on every mode change, as `redirect_to_workspace` does |
| Closing the main window hides it and leaves the workspace unlocked; on Windows, minimizing does too | `handle_rendered_window_event` | Offer a lock on close, or an idle lock |
| `passbolt.tray.lock-session` and `passbolt.tray.show-popup` are declared but have no handler: they are forwarded to Background. `apps/rendered-webview/src/topics/trayTopics.js` is imported nowhere | `topics/tray_topics.rs` | Handle them or remove them |
| No Rust test covers `tray_service`, `tray_handlers`, the tray routing or the `Tray` CSP | `src-tauri/tests/` | Add state-level tests as for Rendered |

## Webview hardening

| Gap | Where | Idea |
|---|---|---|
| Linux gets no native hardening: `apply_linux_settings` only logs | `webview_security.rs` | WebKitGTK settings: disable developer extras, context menu, back-forward gestures |
| On Windows, the settings of `ICoreWebView2Settings3` to `6` (accelerator keys, autofill, password autosave, pinch zoom, swipe) are skipped when the WebView2 runtime is too old, with a debug line only; the setters' results are ignored | `apply_windows_settings` | Log at `warn!`, or refuse to start below a minimum runtime |
| A failed `harden()` is logged and the webview is shown anyway | `webview_service` | Fail closed: do not show the window |
| `opener:default` grants `allow-default-urls` (`http://*`, `https://*`, `mailto:*`, `tel:*`) and `allow-reveal-item-in-dir` next to the narrow `opener:allow-open-url` scope, in the Rendered and the tray capabilities | `capabilities/rendered-webview.json`, `capabilities/tray-popup.json` | Drop `opener:default` and keep only the scoped `opener:allow-open-url` |
| The Rendered CSP (main window and popup) allows `style-src 'unsafe-inline'`, and so does the Background CSP | `local_folder_service.rs` | Hashes or nonces for the styles the bundles inject |
| The `tauri` dependency enables the `test` and `devtools` features in normal builds | `Cargo.toml` | Move `test` to `[dev-dependencies]`; enable `devtools` in debug builds only |

## Protocol and navigation

| Gap | Where | Idea |
|---|---|---|
| The webview is identified with `host.starts_with(uuid)`, not an exact host match | `ProtocolService::handle_request` | Compare the host with `UUID.passbolt.localhost` exactly |
| Any `index-MODE.html` is generated on request, whatever the current mode | `parse_index_mode` | Serve only the page of the current mode (and `tray` for the tray UUID) |
| The external link whitelist is a prefix match on the raw string | `navigation_service::handle_new_window_requested` | Parse the URL and compare scheme and host, as `is_trusted_origin` does |

## Secrets in memory

| Gap | Where | Idea |
|---|---|---|
| The passphrase and the account kit travel as `serde_json::Value` in `IpcMessage`; `deliver_cached_passphrase` copies the passphrase into a `Value::String`; `send_account_kit` copies the secret into a `json!` value; `after_login` copies it out of the message. These copies are not zeroized. | `auth_service.rs`, `background_handlers.rs` | Serialize directly from the `Zeroizing` value, or zeroize the built strings after emitting |
| `AccountSecret` and `MfaRequest` derive `Debug`, which prints the key or the passphrase if a `{:?}` ever logs them. `tests/models/account_secret.rs` expects a redacted output but is not compiled | `models/account_secret.rs`, `models/mfa_request.rs`, `tests/models.rs` | Implement `Debug` by hand with redacted fields, and declare the test |
| `CredentialCache` is not cleared on logout or **Lock**: the metadata and the encrypted private key stay in memory until exit | `auth_service::logout` | Clear it if the auth screen can read the keyring again |
| JavaScript strings in the three webviews cannot be wiped | Background, Rendered, tray popup | Keep the time a passphrase or a secret stays in a visible webview short |

## Logging

| Gap | Where | Idea |
|---|---|---|
| The three listeners log the full raw payload at `error!` level when it does not parse, printed even without `RUST_LOG` | `ipc_listener_service` | Log the payload length instead |
| `env_logger::init()` runs in every build; `debug_service::init_logger`, which would skip it in release, is never called | `main.rs` | Call `init_logger`, or cap the release level |
| The JavaScript `Logger` and the `NODE_ENV` checks are never silent: both `webpack.config.js` set `mode: 'development'`. The Rendered bundles also embed an inline source map (`devtool: "inline-source-map"`) | `apps/*/webpack.config.js` | Build release bundles with `mode: 'production'` |
| Most JavaScript files still call `console.*` directly, against `.claude/rules/use-logger-not-console.md` | `apps/*/src/` | Move them to `Logger` |

See [Logging and secrets hygiene](logging.md).

## Network

| Gap | Where | Idea |
|---|---|---|
| No certificate pinning: the server is trusted through the system trust store | `build_http_client` | Optional pinning of the server certificate or public key recorded at import |
| `CookieState` stores only `name=value` and sends every cookie to the trusted origin: path, expiry and `Secure` attributes are dropped | `cookie_state.rs`, `harvest_cookies` | Use a cookie jar that honours the attributes, such as `reqwest`'s `cookie_store` |
| The proxied response body is read fully as text, without a size limit, and the client sets no timeout | `handle_fetch`, `build_http_client` | Cap the body size; set a timeout long enough for large imports |

## Native side effects

| Gap | Where | Idea |
|---|---|---|
| The clipboard is never cleared after a copy | `clipboard_service.rs` | Clear it after a delay if it still holds the copied secret |
| Download content has no size limit; after 99 name clashes the original file is overwritten | `download_service.rs` | Cap the size; fail instead of overwriting |
| `pending_requests`, `pending_messages` and `pending_messages_tray` have no TTL and no size limit | `ipc_state.rs` | Sweep them like `request_ids` |

## Robustness

| Gap | Where | Idea |
|---|---|---|
| A failed account save is answered with `IpcMessage::error` on the `requestId` of Background's own message, which no Rendered listener waits for: the import screen never hears about it | `background_handlers::handle_save_account` | Answer on the `requestId` inside the payload, the one Rendered registered |
| `AuthState` still uses `std::sync::Mutex` with `.lock().unwrap()`, and some service code unwraps (`is_valid_uuid` compiles its regex on each call, `navigate_webview` and `to_webview_url` parse URLs, `protocol_service` builds responses), against `.claude/rules/no-unwrap-in-services.md` and `prefer-rwlock.md` | `state/auth_state.rs`, services | Use `utils::sync`, a `LazyLock<Regex>`, and `let ... else` |
| Background registers `passbolt.auth.logout` twice, in `events/desktopEvents.js` and `events/authEvents.js` | Background webview | Keep one listener |
| A message sent to Background while its page loads is dropped, not buffered | `handlers::forward_to_background` | Buffer it like the Rendered messages |

## Account data

- RBAC denies injected by `rbac_service` only hide features in the UI; the server remains the authority.
- Rust has no topic that updates `server_public_armored_key` in the keyring after a server key replacement. See [Key verification](key-verification.md).

## Closed since the previous review

- WebView2 hardening is applied on Windows (`apply_windows_settings`): context menus, script dialogs, zoom, status bar, host objects, DevTools, accelerator keys, autofill, password autosave, pinch zoom, swipe navigation.
- The Rust tests no longer use the old `.passbolt.local` suffix.
- Request IDs carry their origin, so a response goes back only to the webview that asked, and only Rendered may answer a Background prompt.

## Related

- [Security model and threat model](threat-model.md)
- [Webview isolation](webview-isolation.md)
- [IPC whitelisting and response interception](ipc-whitelisting.md)
- [System tray](../services/tray.md)
- [Contributing](../contributing/README.md)
