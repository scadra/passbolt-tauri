---
title: Known limitations and hardening ideas
sidebar_position: 13
---

# Known limitations and hardening ideas

Review the gaps visible in the current code, each with where it comes from and a way to close it.

Every item below is grounded in the code of this repository or of the dependencies it pins. None of them is a confirmed exploit; treat them as a review checklist.

## IPC sender separation

### The per-webview listeners do not filter the sender

`ipc_listener_service` registers `rendered-ipc-message` on the Rendered window and `background-ipc-message` on the Background window with `webview.listen()`, expecting each handler to receive only the events of its own webview. In Tauri 2.10.3:

- the JavaScript `emit()` calls the `plugin:event|emit` command, whose handler is `app.emit(event, payload)`: it carries no sender;
- `Listeners::emit` calls every Rust handler registered for the event name; `match_any_or_filter` returns `true` for every target when no filter is given.

So an event named `background-ipc-message` reaches `BackgroundTopicService` whichever webview emitted it. The isolation hook allows both names from both webviews, and the `windows` objects attached to `core:event:allow-emit` are not read by the `emit` command. A script running in the Rendered webview could therefore send reserved topics (`passbolt.background.save-account`, `passbolt.background.rotate-private-key`, `passbolt.http.fetch`, ...) through `background-ipc-message`, around `AllowedTopics::is_allowed_from_rendered`.

### JavaScript listeners receive targeted events

`@tauri-apps/api/event`'s `listen()` registers with target `{ kind: 'Any' }` unless told otherwise. In `emit_js_filter`, a handler whose target is `Any` matches every `emit_to`, in whichever webview it was registered. The isolation hook lets both webviews listen on all four channel names, so a listener on `background-ipc-forward` in the Rendered webview would also receive what Rust sends to Background, including `passbolt.account.set-current` and `passbolt.background.store-passphrase`.

:::caution
These two points come from reading the Tauri 2.10.3 sources (`src/event/plugin.rs`, `src/event/listener.rs`, `src/manager/mod.rs`). Confirm them with an end-to-end test before acting on them. The existing tests in `src-tauri/tests/services/ipc_listener_service.rs` only cover payload parsing.
:::

Ideas to close them:

- Carry the sender from a source Tauri authenticates: a `#[tauri::command]` that takes a `tauri::Webview` parameter knows its caller's label, unlike an event.
- In each `IPCHandler.js`, listen with an explicit target (`{ target: { kind: 'WebviewWindow', label } }`), and in Rust check the label in a command rather than trusting the event name.
- Remove the other webview's channel names from what the isolation hook allows, if a per-webview hook or per-window capability can express it.

## Webview hardening

| Gap | Where | Idea |
|---|---|---|
| Windows and Linux get no native hardening: `apply_windows_settings` and `apply_linux_settings` only log | `webview_security.rs` | Implement the WebView2 settings listed in the module (`SetIsPasswordAutosaveEnabled(false)`, `SetAreHostObjectsAllowed(false)`, `SetAreDefaultScriptDialogsEnabled(false)`, `SetAreDefaultContextMenusEnabled(false)`, `SetAreBrowserAcceleratorKeysEnabled(false)`, `SetIsSwipeNavigationEnabled(false)`) and the WebKitGTK equivalents |
| A failed `harden()` is logged and the webview is shown anyway | `webview_service::create_webviews` | Fail closed: do not show the window |
| `opener:default` grants `allow-default-urls` (`http://*`, `https://*`, `mailto:*`, `tel:*`) and `allow-reveal-item-in-dir` next to the narrow `opener:allow-open-url` scope | `capabilities/rendered-webview.json` | Drop `opener:default` and keep only the scoped `opener:allow-open-url` |
| Both CSPs allow `style-src 'unsafe-inline'` | `local_folder_service.rs` | Hashes or nonces for the styles the bundles inject |
| The `tauri` dependency enables the `test` feature in normal builds | `Cargo.toml` | Move it to `[dev-dependencies]` |

## Protocol and navigation

| Gap | Where | Idea |
|---|---|---|
| The webview is identified with `host.starts_with(uuid)`, not an exact host match | `ProtocolService::handle_request` | Compare the host with `UUID.passbolt.localhost` exactly |
| The external link whitelist is a prefix match on the raw string | `navigation_service::handle_new_window_requested` | Parse the URL and compare scheme and host, as `is_trusted_origin` does |

## Secrets in memory

| Gap | Where | Idea |
|---|---|---|
| The passphrase and the account kit travel as `serde_json::Value` in `IpcMessage`; `deliver_cached_passphrase` copies the passphrase into a `Value::String`; `send_account_kit` copies the secret into a `json!` value. These copies are not zeroized. | `auth_service.rs`, `background_handlers.rs` | Serialize directly from the `Zeroizing` value, or zeroize the built strings after emitting |
| `AccountSecret` and `MfaRequest` derive `Debug`, which prints the key or the passphrase if a `{:?}` ever logs them | `models/account_secret.rs`, `models/mfa_request.rs` | Implement `Debug` by hand with redacted fields |
| `CredentialCache` is not cleared on logout: the metadata and the encrypted private key stay in memory until exit | `auth_service::logout` | Clear it if the auth screen can read the keyring again |
| JavaScript strings in both webviews cannot be wiped | Background, Rendered | Keep the time a passphrase stays in the Rendered webview short |

## Logging

The parse-error branch of `ipc_listener_service` logs the full raw payload at `error!` level, printed even without `RUST_LOG`. Log the payload length instead. See [Logging and secrets hygiene](logging.md).

## Network

| Gap | Where | Idea |
|---|---|---|
| No certificate pinning: the server is trusted through the system trust store | `build_http_client` | Optional pinning of the server certificate or public key recorded at import |
| `CookieState` stores only `name=value` and sends every cookie to the trusted origin: path, expiry and `Secure` attributes are dropped | `cookie_state.rs`, `harvest_cookies` | Use a cookie jar that honours the attributes, such as `reqwest`'s `cookie_store` |
| The proxied response body is read fully as text, without a size limit | `handle_fetch` | Cap the body size |

## Native side effects

| Gap | Where | Idea |
|---|---|---|
| The clipboard is never cleared after a copy | `clipboard_service.rs` | Clear it after a delay if it still holds the copied secret |
| Download content has no size limit; after 99 name clashes the original file is overwritten | `download_service.rs` | Cap the size; fail instead of overwriting |
| `pending_requests` and `pending_messages` have no TTL | `ipc_state.rs` | Sweep them like `request_ids` |

## Account data

- RBAC denies injected by `rbac_service` only hide features in the UI; the server remains the authority.
- Rust has no topic that updates `server_public_armored_key` in the keyring after a server key replacement. See [Key verification](key-verification.md).

## Related

- [Security model and threat model](threat-model.md)
- [Webview isolation](webview-isolation.md)
- [IPC whitelisting and response interception](ipc-whitelisting.md)
- [Contributing](../contributing/README.md)
