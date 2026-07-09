---
title: Background to Rendered
sidebar_position: 6
---

# Background to Rendered

This page lists what Rust does with each message from Background: the natively handled topics, the events it relays to the UI, and the responses it forwards.

## Where it enters

`register_background_listener` (`src-tauri/src/services/ipc_listener_service.rs`) listens on `background-ipc-message` on the Background window and calls `BackgroundTopicService::handle` (`src-tauri/src/services/background_topic_service.rs`).

Unlike `RenderedTopicService`, `BackgroundTopicService` has no whitelist: it is a `match` on the topic. A topic it does not match is accepted only if it is a UUID, as a response. Everything else is dropped with `Unknown non-UUID topic, dropping`.

```mermaid
flowchart TD
  A["message from Background"] --> B{"topic matched by an arm?"}
  B -- "yes" --> C["native handler"]
  B -- "no" --> D{"is_valid_uuid topic?"}
  D -- "no" --> E["drop: Unknown non-UUID topic"]
  D -- "yes" --> F["handle_response_forward"]
  F --> G{"claim_response topic?"}
  G -- "None" --> H["drop: Response to an unknown request"]
  G -- "Some" --> I{"original topic is passbolt.rbacs.find-me?"}
  I -- "yes" --> J["inject_desktop_denies"] --> K["forward_to_rendered"]
  I -- "no" --> K
```

## Native topics

The handlers live in `src-tauri/src/services/topics/background_handlers.rs` (imported as `bg`). One row per topic, in the order of the `match`.

| Topic | Constant | Handler | What Rust does |
|---|---|---|---|
| `passbolt.background.is-ready` | `config::BACKGROUND_READY` | `handle_background_ready` | Sets `background_ready`. Resolves a pending `save-account` request with `IpcMessage::success` to Rendered. Calls `auth_service::deliver_cached_passphrase`. Sends the bilateral handshake if Rendered is ready. |
| `passbolt.background.listener-ready` | `config::BACKGROUND_LISTENER_READY` | `handle_listener_ready` | Calls `auth_service::send_account_kit`: reads the account metadata and secret from `CredentialCache`, or the keyring, and sends `passbolt.account.set-current` with a fresh request ID to Background. Skipped when there is no account. |
| `passbolt.auth.after-login` | `AuthenticationTopics::AFTER_LOGIN` | `handle_after_login` | Reads the passphrase (`message` as a string), calls `auth_service::after_login`: ends a pending import (`mark_signed_in`), caches the passphrase in `AuthState`, then `redirect_to_workspace` resets the state and navigates Background to the workspace. |
| `passbolt.auth.redirect-to-mfa` | `AuthenticationTopics::REQUIRE_MFA` | `handle_require_mfa` | Parses `MfaRequest` (`passphrase`, `provider` default `totp`), calls `auth_service::require_mfa`: caches the passphrase, injects the cookies into the Rendered webview, sets `mfa_active`, navigates Rendered to the MFA page of the trusted domain. |
| `passbolt.auth.logout` | `AuthenticationTopics::LOG_OUT` | `handle_logout` | Calls `auth_service::logout`: clears `CookieState`, navigates both webviews to the auth mode. |
| `passbolt.background.save-account` | `config::SAVE_ACCOUNT` | `handle_save_account` | Calls `account_service::save_account`: parses the account kit, writes it to the keyring, caches it, sets the trusted domain, the auth mode and `import_pending`, registers the pending request, navigates both webviews to the auth mode. On failure, sends `IpcMessage::error` to Rendered. |
| `passbolt.background.authentication-error` | `config::BACKGROUND_AUTHENTICATION_ERROR` | `handle_authentication_error` | Calls `account_service::rollback_import`. Only when an import is pending: removes the account from the keyring, clears the trusted domain, goes back to the import mode. An established account is kept. |
| `passbolt.background.set-theme` | `config::BACKGROUND_SET_THEME` | `handle_vault_write` | `settings_service::apply_vault_write` writes the theme (a string) to the keyring metadata, then the message is relayed to Rendered with `buffer_or_forward_to_rendered`. |
| `passbolt.background.set-locale` | `config::BACKGROUND_SET_LOCALE` | `handle_vault_write` | Same, for the locale (a string). |
| `passbolt.background.set-security-token` | `config::BACKGROUND_SET_SECURITY_TOKEN` | `handle_vault_write` | Same, for the security token (a `SecurityToken` object). |
| `passbolt.background.rotate-private-key` | `config::BACKGROUND_ROTATE_KEY` | `handle_rotate_key` | Reads the armored key (`message` as a string). `settings_service::rotate_private_key` checks it with `key_validation::check_rotated_private_key` against the public key of the account and writes it to the keyring. On success, `CredentialCache::replace_private_key`. Not relayed. |
| `passbolt.auth.after-logout` | `config::BACKGROUND_AFTER_LOGOUT` | `handle_after_logout` | Session expired: `auth_service::after_logout` sets the mode to auth, then the message is relayed to Rendered, which shows the dialog. Its **Sign in** button sends `passbolt.tab.reload`, which reloads into the auth mode. |
| `passbolt.background.localstorage-update` | `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_UPDATE` | `handlers::buffer_or_forward_to_rendered` | Relayed, renamed `passbolt.rendered.localstorage-update`. |
| `passbolt.background.localstorage-delete` | `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_DELETE` | `handlers::buffer_or_forward_to_rendered` | Relayed, renamed `passbolt.rendered.localstorage-delete`. |
| `passbolt.background.localstorage-clear` | `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_CLEAR` | `handlers::buffer_or_forward_to_rendered` | Relayed, renamed `passbolt.rendered.localstorage-clear`. |
| `passbolt.progress.open-progress-dialog` | `ProgressTopics::PROGRESSOPENDIALOG` | `handlers::buffer_or_forward_to_rendered` | Relayed as is. |
| `passbolt.progress.update-goals` | `ProgressTopics::PROGRESSUPDATEGOALS` | `handlers::buffer_or_forward_to_rendered` | Relayed as is. |
| `passbolt.progress.close-progress-dialog` | `ProgressTopics::PROGRESSCLOSEDIALOG` | `handlers::buffer_or_forward_to_rendered` | Relayed as is. |
| `passbolt.progress.update` | `ProgressTopics::PROGRESSUPDATE` | `handlers::buffer_or_forward_to_rendered` | Relayed as is. |
| `passbolt.passphrase.request` | `SecretTopics::PASSPHRASE_REQUEST` | `handle_request_to_rendered` | Registers the `requestId` in `background_request_ids` when it is a valid UUID, then relays to Rendered. |
| `passbolt.folders.move-strategy.request` | `FolderTopics::MOVE_STRATEGY_REQUEST` | `handle_request_to_rendered` | Same. |
| `passbolt.clipboard.copy` | `config::BACKGROUND_CLIPBOARD` | `handle_clipboard` | Reads a `ClipboardRequest` (a string or `{text}`, after `unwrap_ipc_array`) and writes it with `clipboard_service::write_to_clipboard`. Ignores an empty text. |
| `passbolt.background.clipboard-set-text` | `config::BACKGROUND_CLIPBOARD_SET_TEXT` | `handle_clipboard` | Same. Background overrides `navigator.clipboard.writeText` in the workspace to send this topic. |
| `passbolt.background.download-file` | `config::BACKGROUND_DOWNLOAD_FILE` | `handle_download_file` | Reads a `DownloadRequest` (`content`, `filename` default `download`) and calls `download_service::download`, which saves it to the downloads folder. |
| `passbolt.background.get-cookie` | `config::BACKGROUND_GET_COOKIE` | `handle_get_cookie` | Reads the cookie name, looks it up in `CookieState` with `cookie_service::get_cookie`, answers Background with `IpcMessage::success(request_id, value or null)`. |
| `passbolt.http.fetch` | `config::BACKGROUND_HTTP_FETCH` | `handle_http_fetch` | Needs a `requestId`. Parses `HttpFetchRequest`, spawns `http_fetch_service::handle_fetch` with the trusted domain, `CookieState` and the shared `reqwest` client, then answers Background with `IpcMessage::success(request_id, FetchResponse)`. |
| any UUID | | `handle_response_forward` | The response to a request of Rendered or of Rust. Claimed once in `request_ids`, RBAC rules injected for `passbolt.rbacs.find-me`, then forwarded with `forward_to_rendered`. |

## Topics in the whitelist that Background cannot use

`AllowedTopics` lists 21 native constants, but `BackgroundTopicService` does not use `AllowedTopics`. These native constants have no arm in its `match`, so when Background sends them they are dropped as unknown non-UUID topics:

| Topic | Who uses it |
|---|---|
| `passbolt.background.store-passphrase` | Rust to Background, `deliver_cached_passphrase`. |
| `passbolt.account.set-current` | Rust to Background, `send_account_kit`. |
| `passbolt.rendered.is-ready` | Rendered to Rust, and Rust to Background in the handshake. |
| `passbolt.rendered.asset-fetch` | Rendered to Rust. |
| `passbolt.tab.reload` | Rendered to Rust. |
| `passbolt.error`, `passbolt.background.import` | Constants defined in `config.rs` and in `appEventEnumeration.js`, not handled by either topic service. |

Any other business topic Background might emit without a request ID, such as a topic of the extension meant for the UI, is dropped the same way. Only the topics above reach Rendered.

## The relay to Rendered

Two helpers of `src-tauri/src/services/topics/handlers.rs` send to Rendered:

| Helper | Checks | When the check fails |
|---|---|---|
| `forward_to_rendered` | `is_rendered_page_loaded()` | Pushes the message to `pending_messages`. |
| `buffer_or_forward_to_rendered` | `is_background_ready()`, then `forward_to_rendered` | Pushes the message to `pending_messages`. |

`buffer_or_forward_to_rendered` also calls `remap_topic_for_rendered`, which renames the three `passbolt.background.localstorage-*` topics to `passbolt.rendered.localstorage-*`. Responses (`handle_response_forward`) and the answers of Rust use `forward_to_rendered` directly, without the `background_ready` check.

The emit itself is spawned on `tauri::async_runtime`: `app.emit_to("rendered-webview", "rendered-ipc-forward", &ipc)`.

## Example: a voluntary logout

```mermaid
sequenceDiagram
  participant RV as Rendered
  participant R as Rust
  participant BG as Background
  RV->>R: passbolt.auth.logout, requestId X
  R->>R: allowed, add_request_id(X)
  R->>BG: forward
  BG->>BG: AuthLogoutController signs out on the API
  BG->>R: passbolt.auth.logout
  R->>R: handle_logout: cookies cleared
  R->>RV: navigate to index-auth.html
  R->>BG: navigate to index-auth.html
```

The same topic travels both ways: from Rendered it is a business request forwarded to Background; from Background it is a native topic that Rust acts on.

## Related

- [Rendered to Background](rendered-to-background.md)
- [Buffering and the ready handshake](buffering-and-ready.md)
- [Request and response](request-response.md)
- [Services](../services/README.md)
- [Security](../security/README.md)
