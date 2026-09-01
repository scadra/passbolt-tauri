---
title: IPC whitelisting and response interception
sidebar_position: 6
---

# IPC whitelisting and response interception

See which messages Rust accepts from each webview, how request IDs are tracked so a response is delivered only once, only to someone who asked, and to the webview that asked, and how Rust rewrites the RBAC response.

## The envelope

Every message is an `IpcMessage` (`src-tauri/src/models/ipc_message.rs`):

| Field | JSON | Role |
|---|---|---|
| `topic` | `topic` | What the message is. For a response, the request ID. |
| `status` | `status` | `SUCCESS` or `ERROR` on responses. |
| `message` | `message` | Any JSON payload. |
| `request_id` | `requestId` | UUID that the response will use as its topic. |
| `with_multiple_param` | `withMultipleParam` | Payload is a JSON-encoded argument list. |

`ipc_listener_service::parse_ipc_payload` ignores an empty or `null` payload and logs a parse error for anything that is not a valid envelope. The isolation hook has already refused any emit without a non-empty `topic` string.

## Messages from Rendered and the tray popup

`rendered-ipc-message` and `tray-ipc-message` each have their own `RenderedTopicService`, called with `WebviewOrigin::Rendered` or `WebviewOrigin::Tray`. Both get the same checks, in this order:

```mermaid
flowchart TD
  A["Message on rendered-ipc-message or tray-ipc-message"] --> B{"origin Rendered, topic a UUID and a pending Background request?"}
  B -- yes --> F1["Forward the answer to Background, once"]
  B -- no --> C{"is_allowed_from_rendered?"}
  C -- no --> D1["Drop, warn"]
  C -- yes --> E{"requestId present?"}
  E -- "yes, not a UUID" --> D2["Drop, warn"]
  E -- "yes, valid" --> R["add_request_id with origin"]
  E -- no --> S
  R --> S{"Native topic?"}
  S -- "passbolt.rendered.is-ready" --> N1["Ready handshake"]
  S -- "passbolt.rendered.asset-fetch" --> N2["Serve embedded asset"]
  S -- "passbolt.tab.reload" --> N3["Reload both webviews"]
  S -- "passbolt.rbacs.find-me" --> N4["Register for interception, forward"]
  S -- "tray and tabs topics" --> N5["Window show or hide, opener, reply to origin"]
  S -- other --> F2["Forward to Background"]
```

### The topic whitelist

`AllowedTopics::default()` (`src-tauri/src/models/messaging.rs`) builds a `HashSet` from:

- every topic declared with `define_topics!` in the 37 modules of `src-tauri/src/topics/` (accounts, resources, folders, secrets, users, groups, MFA, RBAC, settings, SSO, remember-me, quick access, tray and so on): 153 entries, 152 distinct strings;
- 21 native constants from `src-tauri/src/config.rs`, such as `passbolt.rendered.is-ready`, `passbolt.http.fetch` or `passbolt.background.store-passphrase`.

That makes 171 distinct topics. A topic outside that set is dropped with the warning `DROP topic not allowed from Rendered or Tray`, which names the topic, the origin and the `requestId`.

### Reserved topics

Some known topics hand Background an account, a passphrase, a key or a session event. Neither visible webview has a reason to send them, so `is_allowed_from_rendered` refuses these 22 topics on both channels, although they are known:

| Reserved topic | Why Rendered and the tray must not send it |
|---|---|
| `passbolt.background.is-ready`, `passbolt.background.listener-ready` | Would fake the Background ready handshake. |
| `passbolt.background.store-passphrase` | Would push a passphrase into Background. |
| `passbolt.background.authentication-error` | Would trigger the import rollback. |
| `passbolt.background.set-theme`, `set-locale`, `set-security-token` | Would write to the keyring. |
| `passbolt.background.rotate-private-key` | Would replace the stored private key. |
| `passbolt.background.download-file` | Would write a file to the Downloads folder. |
| `passbolt.background.get-cookie` | Would read a session cookie. |
| `passbolt.account.set-current` | Would set the account kit. |
| `passbolt.background.save-account` | Would write an account to the keyring. |
| `passbolt.http.fetch` | Would make Rust send an HTTP request. |
| `passbolt.error`, `passbolt.background.import` | Native topics of the Windows app. |
| `passbolt.auth.after-logout` | Would fake a session expiry. |
| `passbolt.background.clipboard-set-text` | Would write to the clipboard. |
| `passbolt.auth.after-login`, `passbolt.auth.redirect-to-mfa` | Would fake a sign-in and cache a passphrase. |
| `passbolt.background.localstorage-update`, `-delete`, `-clear` | Would fake a storage sync. |

These rules come from the `security/d0-hardening` work (commits `ce6bc73` "tell apart the topics Rendered may send" and `e869ea5` "refuse reserved topics coming from Rendered").

### Request ID validation

A `requestId` coming from Rendered or the tray must match:

```rust title="src-tauri/src/services/rendered_topic_service.rs"
r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-5][0-9a-f]{3}-[089ab][0-9a-f]{3}-[0-9a-f]{12}$"
```

Lowercase hex, version 0 to 5, RFC 4122 variant. A message with an invalid ID is dropped. A valid one is registered in `IpcState::request_ids` with its creation time and its `WebviewOrigin`.

The routing that follows is by topic name only: the handlers of tray topics (`passbolt.tray.*`, `passbolt.quickaccess.update-window-height`) do not check that the tray sent them, and the tray may send `passbolt.rendered.is-ready` or `passbolt.tab.reload`.

## Messages from Background

`BackgroundTopicService::handle` first matches the native topics (ready handshake, sign-in, MFA, logout, account save, keyring writes, key rotation, clipboard, download, cookie, HTTP fetch, storage sync, progress dialogs, prompts). Everything else must be a response:

1. A topic that is not a UUID is dropped: `Unknown non-UUID topic, dropping`.
2. A UUID topic goes to `handle_response_forward`, which calls `IpcState::claim_response`.
3. `claim_response` removes the ID from `request_ids` and returns its origin and its pending topic. If it was not there (never asked, expired or already answered), the response is dropped: `[BgResponse] Response to an unknown request, dropping`.
4. `handlers::forward_to_origin` sends the response on `rendered-ipc-forward` or `tray-ipc-forward`, after the RBAC rewrite when the request was `passbolt.rbacs.find-me`.

This stops Background from answering a request nobody made, or answering the same request twice, and keeps the tray's answers out of the main window and the other way round.

## Request ID lifecycle

| Collection | Filled by | Emptied by | TTL |
|---|---|---|---|
| `request_ids` | A Rendered or tray request with a valid `requestId`, tagged with its origin; `auth_service::send_account_kit` (tagged `Rendered`) | `claim_response` (one-shot) | `REQUEST_ID_TTL_SECONDS = 1800`, swept on each `add_request_id` |
| `background_request_ids` | `handle_request_to_rendered` for `passbolt.passphrase.request` and `passbolt.folders.move-strategy.request` | `proceed_background_request_id` when Rendered answers (one-shot) | 1800 s, swept on each insert |
| `pending_requests` | `handle_rbac_request`; `account_service::save_account` for `passbolt.background.save-account` | `claim_response`, `take_pending_request_by_topic` | None |
| `pending_messages` | Background-to-Rendered messages while Background is not ready, or while the Rendered page is loading | `drain_pending_messages` on `passbolt.rendered.is-ready`, `clear_pending_messages` on mode change | None |
| `pending_messages_tray` | `localstorage` sync messages while the tray popup is not ready | `drain_pending_messages_tray` on `passbolt.tray.is-ready`, cleared on mode change | None |

The thirty-minute TTL (commit `027a66a`) leaves room for long operations such as a large import or share.

### Prompts that Background asks Rendered

When Background needs the user, for example to enter the passphrase, it sends `passbolt.passphrase.request` with a `requestId`. Rust records the ID in `background_request_ids` and forwards the prompt. Rendered answers with a message whose topic is that ID; `RenderedTopicService` checks it first and forwards it to Background only if it came on the Rendered channel and the ID is pending, then forgets it. The tray popup cannot answer a prompt.

```mermaid
sequenceDiagram
  participant BG as Background
  participant R as Rust
  participant RV as Rendered
  BG->>R: passbolt.passphrase.request, requestId=ID
  R->>R: add_background_request_id(ID)
  R->>RV: forward prompt
  RV->>R: topic=ID, passphrase
  R->>R: proceed_background_request_id(ID), true once
  R->>BG: forward answer
```

## RBAC response interception

The desktop app does not offer every web feature. When Rendered asks `passbolt.rbacs.find-me`, `handle_rbac_request` records the request in `pending_requests`. When the response comes back, `claim_response` returns the original topic and `rbac_service::inject_desktop_denies` rewrites the array before it reaches Rendered.

| UI action forced to `Deny` |
|---|
| `Administration.viewWorkspace` |
| `Duo.configuration` |
| `Avatar.upload` |
| `Mobile.transfer` |
| `Desktop.transfer` |
| `Profil.accountRecovery` |

An existing entry gets its `control_function` set to `Deny`. A missing one is added as an `RbacEntry` with random UUIDs and `foreign_model: "UiAction"`.

:::note
RBAC here hides features in the UI. The server still enforces its own RBAC on every API call.
:::

## Related

- [Webview isolation](webview-isolation.md)
- [Secrets lifecycle](secrets-lifecycle.md)
- [Known limitations](known-limitations.md)
- [IPC](../ipc/README.md)
