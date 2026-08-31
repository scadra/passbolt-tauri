---
title: Rendered and tray to Background
sidebar_position: 5
---

# Rendered and tray to Background

This page follows a message from the UI or from the tray popup through `RenderedTopicService`: the checks it passes, the topics Rust handles itself, and the forward to Background.

## Where it enters

`register_listeners` (`src-tauri/src/services/ipc_listener_service.rs`) runs once in the `setup` of `src-tauri/src/main.rs`. Two of its listeners lead here:

| Listener | Channel | Calls |
|---|---|---|
| `register_rendered_listener` | `rendered-ipc-message` | `RenderedTopicService::handle(app, state, ipc, WebviewOrigin::Rendered)` |
| `register_tray_listener` | `tray-ipc-message` | `RenderedTopicService::handle(app, state, ipc, WebviewOrigin::Tray)` |

Each listener parses the payload with `parse_ipc_payload` and owns its own `RenderedTopicService::default()`, which builds its `AllowedTopics` whitelist once, at startup, not per message.

Rendered and the tray get the same checks and the same routes. The origin changes three things: who may answer a prompt of Background, where the answer of Background goes, and where Rust sends its own answers.

## The decision path

```mermaid
flowchart TD
  A["message from Rendered or the tray"] --> B{"origin Rendered and topic is a UUID that Background waits for?"}
  B -- "yes" --> F1["forward_to_background, done"]
  B -- "no" --> C{"is_allowed_from_rendered topic?"}
  C -- "no" --> D1["drop: topic not allowed from Rendered or Tray"]
  C -- "yes" --> E{"requestId present?"}
  E -- "no" --> G["route by topic"]
  E -- "yes" --> H{"is_valid_uuid requestId?"}
  H -- "no" --> D2["drop: Invalid requestId"]
  H -- "yes" --> I["add_request_id with the origin"] --> G
  G --> J{"topic"}
  J -- "readiness" --> K1["handle_rendered_ready or handle_tray_ready"]
  J -- "assets, reload, RBAC" --> K2["rendered_handlers.rs"]
  J -- "tray window and tabs topics" --> K3["rendered_handlers.rs, tray_handlers.rs"]
  J -- "any other allowed topic" --> K5["forward_to_background"]
```

### Step 1: answers to Background prompts

If the origin is `WebviewOrigin::Rendered`, the topic is a valid UUID **and** `state.ipc.proceed_background_request_id(topic)` returns `true`, the message is the answer of the user to a prompt of Background (`passbolt.passphrase.request` or `passbolt.folders.move-strategy.request`). It is forwarded to Background at once, and the ID is consumed. Background sends these prompts to Rendered only, so an answer from the tray is never accepted. See [Request and response](request-response.md).

### Step 2: the whitelist

`AllowedTopics::is_allowed_from_rendered(topic)` returns `true` only when the topic is in the whitelist and not in the reserved set:

```rust title="src-tauri/src/models/messaging.rs"
pub fn is_allowed_from_rendered(&self, topic: &str) -> bool {
    self.is_allowed(topic) && !self.reserved_topics.contains(topic)
}
```

- The whitelist (`topics`) is every value of the 37 topic modules plus the 21 native constants of `config.rs`, 171 distinct strings in all. See [Topic system](topic-system.md).
- The reserved set (`reserved_topics`) is 22 topics that neither Rendered nor the tray has a reason to send: Rust sends them to Background, or Background sends them to Rust or to Rendered.

A refused topic is logged with `DROP topic not allowed from Rendered or Tray`, the origin and the request ID.

#### Reserved topics

| Topic | Constant | Why Rendered may not send it |
|---|---|---|
| `passbolt.background.is-ready` | `config::BACKGROUND_READY` | Announces Background. |
| `passbolt.background.listener-ready` | `config::BACKGROUND_LISTENER_READY` | Triggers the account kit delivery. |
| `passbolt.background.store-passphrase` | `config::BACKGROUND_STORE_PASSPHRASE` | Hands Background a passphrase. |
| `passbolt.background.authentication-error` | `config::BACKGROUND_AUTHENTICATION_ERROR` | Can roll back an import. |
| `passbolt.background.set-theme` | `config::BACKGROUND_SET_THEME` | Writes the keyring. |
| `passbolt.background.set-locale` | `config::BACKGROUND_SET_LOCALE` | Writes the keyring. |
| `passbolt.background.set-security-token` | `config::BACKGROUND_SET_SECURITY_TOKEN` | Writes the keyring. |
| `passbolt.background.rotate-private-key` | `config::BACKGROUND_ROTATE_KEY` | Writes the private key. |
| `passbolt.background.download-file` | `config::BACKGROUND_DOWNLOAD_FILE` | Writes a file to disk. |
| `passbolt.background.get-cookie` | `config::BACKGROUND_GET_COOKIE` | Reads the session cookies. |
| `passbolt.account.set-current` | `config::ACCOUNT_SET_CURRENT` | Hands Background an account. |
| `passbolt.background.save-account` | `config::SAVE_ACCOUNT` | Writes an account to the keyring. |
| `passbolt.http.fetch` | `config::BACKGROUND_HTTP_FETCH` | Makes an HTTP call. |
| `passbolt.error` | `config::ERROR` | Native topic of Background. |
| `passbolt.background.import` | `config::BACKGROUND_IMPORT` | Native topic of Background. |
| `passbolt.auth.after-logout` | `config::BACKGROUND_AFTER_LOGOUT` | Session event. |
| `passbolt.background.clipboard-set-text` | `config::BACKGROUND_CLIPBOARD_SET_TEXT` | Writes the system clipboard. |
| `passbolt.auth.after-login` | `AuthenticationTopics::AFTER_LOGIN` | Carries the passphrase and switches to the workspace. |
| `passbolt.auth.redirect-to-mfa` | `AuthenticationTopics::REQUIRE_MFA` | Navigates Rendered to the MFA page. |
| `passbolt.background.localstorage-update` | `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_UPDATE` | Storage sync source. |
| `passbolt.background.localstorage-delete` | `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_DELETE` | Storage sync source. |
| `passbolt.background.localstorage-clear` | `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_CLEAR` | Storage sync source. |

:::note
`passbolt.clipboard.copy` (`config::BACKGROUND_CLIPBOARD`), `passbolt.auth.logout`, `passbolt.rendered.is-ready`, `passbolt.tab.reload` and `passbolt.rendered.asset-fetch` are **not** reserved. Rendered sends the first two to Background through the normal forward, and the last three to Rust.
:::

### Step 3: the request ID

When `requestId` is present it must pass `is_valid_uuid`, or the message is dropped with `Invalid requestId`. A valid one is registered with `state.ipc.add_request_id(id)`, so the reply of Background can pass later.

### Step 4: routing

| Topic | Handler | What Rust does |
|---|---|---|
| `passbolt.rendered.is-ready` | `rv::handle_rendered_ready` | Sets `rendered_ready`, drains `pending_messages` to Rendered, sends the bilateral handshake when Background is ready too. Not forwarded. See [Buffering and the ready handshake](buffering-and-ready.md). |
| `passbolt.rendered.asset-fetch` | `rv::handle_asset_fetch` | Needs a `requestId`. Reads the path (`unwrap_ipc_array`), calls `asset_service::resolve_asset`, answers Rendered with `IpcMessage::success(request_id, FetchResponse)`. `resolve_asset` refuses an empty path, a path with `..` or one starting with `/` (404). Not forwarded. |
| `passbolt.tab.reload` | `rv::handle_reload` | Calls `navigation_service::navigate_to_current_mode`: resets the ready flags and the buffer, then navigates both webviews to `index-<mode>.html` of the current mode. Sent by the retry button of the unexpected error screen. Not forwarded. |
| `passbolt.rbacs.find-me` | `rv::handle_rbac_request` | Registers the request in `pending_requests` for the desktop deny rules, then forwards. |
| `passbolt.folders.move-strategy.request`, `passbolt.passphrase.request`, `passbolt.progress.open-progress-dialog`, `passbolt.progress.update-goals`, `passbolt.progress.close-progress-dialog`, `passbolt.progress.update` | `handlers::forward_to_background` | Forwarded as is. This arm does the same as the default one. |
| anything else allowed | `handlers::forward_to_background` | Forwarded as is. |

## The forward itself

`forward_to_background` (`src-tauri/src/services/topics/handlers.rs`):

1. Reads `state.navigation.is_background_page_loaded()`. When the Background page is not loaded (it is navigating), the message is **dropped** with `Background page not loaded, dropping`. There is no buffer towards Background.
2. Otherwise it spawns a task on `tauri::async_runtime` that calls `app.emit_to("background-webview", "background-ipc-forward", &ipc)`. The emit runs off the calling thread so it cannot block the macOS main thread.

The message is forwarded unchanged: Rust does not read or rewrite `message`.

## What the checks protect

- A script in Rendered cannot reach a native handler of Background, such as the keyring writes or the HTTP proxy, because those topics are reserved.
- It cannot invent topics: anything outside the whitelist is dropped.
- It cannot answer a prompt of Background that does not exist, nor answer one twice.

The listener comments state that `webview.listen` scopes each listener to its webview. In Tauri 2.10.3, the JS `emit` command calls `app.emit`, which reaches every Rust listener of that event name, so the separation rests on each webview emitting its own event name and on the checks above. See [Security](../security/README.md) for the threat model.

## Related

- [Background to Rendered](background-to-rendered.md)
- [Topic catalog](topic-catalog.md)
- [Request and response](request-response.md)
- [Security](../security/README.md)
