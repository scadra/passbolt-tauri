---
title: Models
sidebar_position: 12
---

# Models

This page lists every struct and enum in `src-tauri/src/models/`, with its fields, serde names and a JSON example.

| Module | Types | Direction |
|---|---|---|
| `ipc_message` | `IpcMessage`, `unwrap_ipc_array` | Both ways |
| `messaging` | `AllowedTopics` | Internal |
| `account_metadata` | `AccountMetadata`, `SecurityToken` | Keyring, Background |
| `account_secret` | `AccountSecret` | Keyring, Background |
| `mfa_request` | `MfaRequest` | From Background |
| `http_fetch_request` | `HttpFetchRequest` | From Background |
| `fetch_response` | `FetchResponse` | To Background and Rendered |
| `clipboard_request` | `ClipboardRequest` | From Background |
| `download_request` | `DownloadRequest` | From Background |
| `rbac_entry` | `RbacEntry`, `RbacAction` | To Rendered |

## IpcMessage

The single envelope of every IPC event, in `models/ipc_message.rs`. Derives `Serialize`, `Deserialize`, `Clone`, `Debug`.

| Field | Rust type | JSON name | Notes |
|---|---|---|---|
| `topic` | `String` | `topic` | Required. For a response, the request ID. |
| `status` | `Option<String>` | `status` | `SUCCESS` or `ERROR` on responses; omitted when `None`. |
| `message` | `Option<serde_json::Value>` | `message` | Any JSON payload; omitted when `None`. |
| `request_id` | `Option<String>` | `requestId` | Defaults to `None`; always serialised, as `null` when absent. |
| `with_multiple_param` | `bool` | `withMultipleParam` | Defaults to false. |

| Constructor | Result |
|---|---|
| `IpcMessage::new(topic, message)` | `status` and `request_id` are `None`. |
| `IpcMessage::success(request_id, message)` | `topic` and `requestId` are the request ID, `status` is `SUCCESS`. |
| `IpcMessage::error(request_id, message)` | Same, with `status` `ERROR`. |

```json title="A request"
{ "topic": "passbolt.rbacs.find-me", "requestId": "<UUID>", "message": [], "withMultipleParam": false }
```

```json title="Its response"
{ "topic": "<UUID>", "status": "SUCCESS", "requestId": "<UUID>", "message": [], "withMultipleParam": false }
```

### unwrap_ipc_array

```rust
pub fn unwrap_ipc_array(value: &serde_json::Value) -> &serde_json::Value
```

The JavaScript `IPCHandler.request()` wraps arguments in an array. This returns the first element of an array (or the array itself when empty), and any other value unchanged. Used by `save_account` and the clipboard, download, cookie, HTTP fetch and asset handlers.

## AllowedTopics

The topic whitelist, in `models/messaging.rs`.

| Field | Content |
|---|---|
| `topics: HashSet<String>` | The `values()` of the 37 `define_topics!` modules (153 entries, 152 distinct strings: `passbolt.password-generator.settings` is declared twice), plus 21 native topics from `config.rs`: 171 distinct topics. |
| `reserved_topics: HashSet<String>` | 22 known topics that Rendered and the tray popup may not send, such as `passbolt.background.save-account`, `passbolt.background.store-passphrase`, `passbolt.http.fetch`, `passbolt.auth.after-login`, `passbolt.auth.redirect-to-mfa` and the three `passbolt.background.localstorage-*` topics. |

| Method | Returns |
|---|---|
| `AllowedTopics::new()` / `default()` | Builds both sets. |
| `is_allowed(topic)` | `topic` is in `topics`. |
| `is_allowed_from_rendered(topic)` | `is_allowed` and not reserved. Applied to the Rendered and the tray channels alike. |

`ipc_listener_service` creates two `RenderedTopicService` values, one per channel, and each owns one instance. The full lists and their rationale are in [IPC](../ipc/README.md).

## AccountMetadata

Public account information, stored as the `account-metadata` keyring entry and sent to Background as `accountMetaData`.

| Field | Type | JSON name |
|---|---|---|
| `domain` | `String` | `domain` |
| `user_id` | `String` | `user_id` |
| `username` | `String` | `username` |
| `first_name` | `String` | `first_name` |
| `last_name` | `String` | `last_name` |
| `security_token` | `SecurityToken` | `security_token` |
| `server_public_armored_key` | `String` | `server_public_armored_key` |
| `user_public_armored_key` | `String` | `user_public_armored_key` |
| `theme` | `Option<String>` | `theme` |
| `locale` | `Option<String>` | `locale` |

### SecurityToken

The anti-phishing token shown on the login screen.

| Field | Type | JSON name |
|---|---|---|
| `code` | `String` | `code` |
| `color` | `String` | `color` |
| `text_color` | `String` | `textcolor` (also reads `textColor`) |

```json
{
  "domain": "https://passbolt.example.com",
  "user_id": "<UUID>",
  "username": "ada@passbolt.example.com",
  "first_name": "Ada",
  "last_name": "Lovelace",
  "security_token": { "code": "ABC", "color": "#ff0000", "textcolor": "#ffffff" },
  "server_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----...",
  "user_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----...",
  "theme": "default",
  "locale": "en-UK"
}
```

## AccountSecret

The passphrase-encrypted private key, stored as `account-secret`. Derives `Zeroize` and `ZeroizeOnDrop`: dropping it, or setting an `Option<AccountSecret>` to `None`, wipes the key. It also derives `Debug`, which prints the armored key: never format it with `{:?}`.

| Field | Type | JSON name |
|---|---|---|
| `user_id` | `String` | `user_id` |
| `user_private_armored_key` | `String` | `user_private_armored_key` |

```json
{ "user_id": "<UUID>", "user_private_armored_key": "-----BEGIN PGP PRIVATE KEY BLOCK-----..." }
```

## MfaRequest

Payload of `passbolt.auth.redirect-to-mfa`. Deserialize only.

| Field | Type | Default |
|---|---|---|
| `passphrase` | `Option<Zeroizing<String>>` | `None` |
| `provider` | `String` | `totp` |

```json
{ "passphrase": "<PASSPHRASE>", "provider": "yubikey" }
```

## HttpFetchRequest

Payload of `passbolt.http.fetch`. Deserialize only.

| Field | Type | Default |
|---|---|---|
| `url` | `String` | required |
| `method` | `String` | `GET` |
| `headers` | `HashMap<String, String>` | empty |
| `body` | `Option<String>` | `None` |

```json
{
  "url": "https://passbolt.example.com/auth/login.json?api-version=v2",
  "method": "POST",
  "headers": { "Content-Type": "application/json", "X-CSRF-Token": "<TOKEN>" },
  "body": "{\"data\":{}}"
}
```

## FetchResponse

The response of `passbolt.http.fetch` and `passbolt.rendered.asset-fetch`, in `models/fetch_response.rs`. Serialize only.

| Field | Type | JSON name | Notes |
|---|---|---|---|
| `status` | `u16` | `status` | HTTP status. |
| `headers` | `HashMap<String, String>` | `headers` | Lower-case names from `reqwest`. |
| `body` | `String` | `body` | Text, or base64 for binary assets. |
| `encoding` | `Option<String>` | `encoding` | `utf8` or `base64`; omitted when `None`. |

| Constructor | Status | Headers | Body | Encoding |
|---|---|---|---|---|
| `new(status, headers, body)` | given | given | given | none |
| `ok_with_encoding(body, content_type, encoding)` | 200 | `content-type` | given | given |
| `not_found()` | 404 | `content-type: text/plain` | `Not found` | `utf8` |
| `error(status, message)` | given | empty | message | none |
| `preflight()` | 200 | `access-control-allow-origin: *`, `access-control-allow-credentials: true`, `access-control-allow-methods: DELETE, POST, GET, OPTIONS, PUT`, `access-control-allow-headers: Content-Type, Authorization, X-Requested-With, x-csrf-token` | empty | none |

`into_value(self) -> serde_json::Value` serialises it for `IpcMessage::success`; on failure it returns `{"status": 500, "headers": {}, "body": "Response serialization error"}`.

```json
{ "status": 403, "headers": {}, "body": "Unauthorized domain: https://attacker.example/" }
```

## ClipboardRequest

Payload of `passbolt.clipboard.copy` and `passbolt.background.clipboard-set-text`. An untagged enum: Deserialize only.

| Variant | JSON |
|---|---|
| `Plain(String)` | `"text to copy"` |
| `Structured { text: String }` | `{"text": "text to copy"}` |

`text(&self) -> &str` returns the text of either variant.

## DownloadRequest

Payload of `passbolt.background.download-file`. Deserialize only.

| Field | Type | Default |
|---|---|---|
| `filename` | `String` | `download` |
| `content` | `String` | required, a data URL |

```json
{ "filename": "passbolt-export.csv", "content": "data:text/csv;base64,bmFtZSx1c2VybmFtZQ==" }
```

## RbacEntry and RbacAction

An RBAC row in the shape of `passbolt.rbacs.find-me`, created by `rbac_service`. Serialize only.

| `RbacEntry` field | Type |
|---|---|
| `id` | `String` |
| `foreign_id` | `String` |
| `role_id` | `String` |
| `control_function` | `String` (`Deny` or `Allow`) |
| `foreign_model` | `String`, always `UiAction` from `new` |
| `action` | `RbacAction` |
| `ui_action` | `RbacAction` |

| `RbacAction` field | Type |
|---|---|
| `id` | `String` |
| `name` | `String` |

`RbacEntry::new(ui_action_name, control_function)` fills every ID with a new UUID v4. See [RBAC](rbac.md) for an example.

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/models/ipc_message.rs` | 6 tests: `new_message_has_only_topic`, `success_response_carries_request_id_as_topic`, `error_response_has_error_status`, `deserializes_camel_case_fields_from_js`, `deserializes_minimal_payload_without_optional_fields`, `serialization_omits_none_fields`. |
| `src-tauri/tests/models/messaging.rs` | 8 tests on `AllowedTopics`: module and native topics allowed, unknown rejected, Rendered may send its own topics but not pass for Rust or Background, reserved topics stay known. |
| `src-tauri/tests/models/account_metadata.rs` | 11 tests: valid JSON, optional fields, missing required fields, extra fields ignored, round trip, the `textColor` alias, invalid JSON. |

:::note
`src-tauri/tests/models/account_secret.rs` expects the `Debug` output of `AccountSecret` to show `[REDACTED]` instead of the key. `tests/models.rs` does not declare it, so it never runs; it would fail against the derived `Debug`.
:::

## Files that are not compiled

`models/app_mode.rs`, `models/index_context.rs` and `models/webview_target.rs` are not declared in `models/mod.rs`. The types in use are `state::AppMode` and `local_folder_service::{IndexContext, WebviewTarget}`.

## Related

- [Application state](state.md): where these models are kept.
- [IPC](../ipc/README.md): the envelope on the wire.
- [Keyring and credentials](keyring-and-credentials.md): how the account models are stored.
