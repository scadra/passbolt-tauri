---
title: Rust services
sidebar_position: 1
---

# Rust services

This section is a module-by-module reference of the Rust backend in `src-tauri/src/`: what each service does, its public functions, the topics that trigger it, the state it touches and its tests.

The IPC routing itself (listeners, topic whitelist, request IDs, buffering) is described in [IPC](../ipc/README.md). The threat model and the reasons behind each check are in [Security](../security/README.md).

## How the backend is laid out

`src-tauri/src/services/mod.rs` groups the services in four layers.

| Layer | Modules | Role |
|---|---|---|
| Topic routing | `rendered_topic_service`, `background_topic_service`, `topics/handlers`, `topics/background_handlers`, `topics/rendered_handlers`, `topics/tray_handlers` | Receive an `IpcMessage`, pick a handler, forward to another webview. |
| Domain services | `auth_service`, `account_service`, `settings_service`, `mfa_service`, `rbac_service`, `http_fetch_service`, `cookie_service`, `clipboard_service`, `download_service`, `asset_service` | Do the work a topic asks for. |
| Infrastructure | `webview_service`, `ipc_listener_service`, `protocol_service`, `local_folder_service`, `navigation_service`, `keyring_service`, `tray_service` | Create the three webviews and the tray icon, serve `passbolt://`, guard navigation, store credentials. |
| Platform utilities | `webview_security`, `url_validation`, `debug_service`, `key_validation` | Harden webviews, compare origins, gate debug output, read OpenPGP key packets. |

Next to `services/`, the crate has `models/` (wire and storage structs), `state/` (the shared `AppState`, one module per part), `topics/` (37 `define_topics!` modules), `utils/` (poison-free locks in `sync.rs`, `to_webview_url` in `url.rs`), `config.rs` (constants and platform URL helpers) and `error.rs` (`AppError`).

```mermaid
flowchart LR
    RV["Rendered webview"] -- "rendered-ipc-message" --> L["ipc_listener_service"]
    TR["Tray popup webview"] -- "tray-ipc-message" --> L
    BG["Background webview"] -- "background-ipc-message" --> L
    L -- "WebviewOrigin Rendered or Tray" --> RTS["RenderedTopicService"]
    L --> BTS["BackgroundTopicService"]
    RTS --> RH["rendered_handlers and tray_handlers"]
    BTS --> BH["background_handlers"]
    RH --> D1["asset_service, navigation_service, window show and hide"]
    BH --> D2["auth, account, settings, http_fetch, cookie, clipboard, download, rbac"]
    D2 --> KR["keyring_service"]
    D2 --> ST["AppState"]
    RH --> ST
    TS["tray_service: icon and menu"] --> D3["auth_service::logout, window show"]
```

## Which topic triggers which service

Every special topic handled natively by Rust, and where it lands. "Rendered or Tray" means `RenderedTopicService`, which serves both channels with the same rules.

| Topic | From | Handler | Service |
|---|---|---|---|
| `passbolt.background.is-ready` | Background | `handle_background_ready` | resolves a pending save-account, `auth_service::deliver_cached_passphrase`, ready handshake with Rendered and the tray |
| `passbolt.background.listener-ready` | Background | `handle_listener_ready` | `auth_service::send_account_kit` |
| `passbolt.auth.after-login` | Background | `handle_after_login` | `auth_service::after_login` |
| `passbolt.auth.redirect-to-mfa` | Background | `handle_require_mfa` | `auth_service::require_mfa` |
| `passbolt.auth.logout` | Background | `handle_logout` | `auth_service::logout` |
| `passbolt.auth.after-logout` | Background | `handle_after_logout` | `auth_service::after_logout`, then forwarded to Rendered |
| `passbolt.background.save-account` | Background | `handle_save_account` | `account_service::save_account` |
| `passbolt.background.authentication-error` | Background | `handle_authentication_error` | `account_service::rollback_import` |
| `passbolt.background.set-theme`, `set-locale`, `set-security-token` | Background | `handle_vault_write` | `settings_service::apply_vault_write`, then forwarded to Rendered |
| `passbolt.background.rotate-private-key` | Background | `handle_rotate_key` | `settings_service::rotate_private_key`, then `CredentialCache::replace_private_key` |
| `passbolt.clipboard.copy`, `passbolt.background.clipboard-set-text` | Background | `handle_clipboard` | `clipboard_service::write_from_ipc` |
| `passbolt.background.download-file` | Background | `handle_download_file` | `download_service::download_from_ipc` |
| `passbolt.background.get-cookie` | Background | `handle_get_cookie` | `cookie_service::handle_get_cookie_ipc` |
| `passbolt.http.fetch` | Background | `handle_http_fetch` | `http_fetch_service::handle_fetch_from_ipc` |
| `passbolt.passphrase.request`, `passbolt.folders.move-strategy.request` | Background | `handle_request_to_rendered` | registers the prompt in `IpcState`, forwards to Rendered |
| a UUID (response) | Background | `handle_response_forward` | `IpcState::claim_response`, `rbac_service::inject_desktop_denies` when the request was `passbolt.rbacs.find-me`, then back to the webview that asked |
| `passbolt.rendered.is-ready` | Rendered or Tray | `handle_rendered_ready` | drains the Rendered buffer, ready handshake |
| `passbolt.tray.is-ready` | Rendered or Tray | `tray_handlers::handle_tray_ready` | drains the tray buffer, tells the tray that Background is ready |
| `passbolt.quickaccess.update-window-height` | Rendered or Tray | `tray_handlers::handle_update_window_height` | resizes the tray popup |
| `passbolt.rendered.asset-fetch` | Rendered or Tray | `handle_asset_fetch` | `asset_service::resolve_asset`, answered to the webview that asked |
| `passbolt.tab.reload` | Rendered or Tray | `handle_reload` | `navigation_service::navigate_to_current_mode` |
| `passbolt.rbacs.find-me` | Rendered or Tray | `handle_rbac_request` | registers the request for `rbac_service` |
| `passbolt.tray.show-main-window`, `passbolt.tray.hide-popup` | Rendered or Tray | `handle_tray_show_main_window`, `handle_tray_hide_popup` | window show or hide |
| `passbolt.tabs.open-website-getting-started-page`, `passbolt.tabs.open-trusted-domain`, `passbolt.active-tab.close` | Rendered or Tray | `handle_open_getting_started`, `handle_open_trusted_domain`, `handle_active_tab_close` | opener or window show and hide, then a `SUCCESS` reply on the same channel |

`passbolt.tray.lock-session` and `passbolt.tray.show-popup` are declared in `TrayTopics` but have no handler: like any other allowed topic, they are forwarded to Background.

Native events also reach the services without IPC:

- the `on_navigation`, `on_new_window` and `on_page_load` callbacks of the Rendered and Background webviews call `navigation_service` (see [Navigation and webviews](navigation-and-webviews.md));
- the tray icon click and the **Open Passbolt**, **Lock** and **Quit** menu items call `tray_service` (see [System tray](tray.md));
- closing the main window hides it instead of quitting (`webview_service::handle_rendered_window_event`).

## Pages

| Page | What it covers |
|---|---|
| [Authentication and account](auth-and-account.md) | `auth_service` and `account_service`: account kit, login, logout, session expiry, import and rollback. |
| [MFA](mfa.md) | `mfa_service` and the MFA flow across `auth_service`, `cookie_service` and `navigation_service`. |
| [Keyring and credentials](keyring-and-credentials.md) | `keyring_service`, the `CredentialCache` and `settings_service`. |
| [Validation helpers](validation.md) | `url_validation::is_trusted_origin` and the OpenPGP packet reader in `key_validation`. |
| [HTTP fetch and cookies](http-fetch-and-cookies.md) | The `reqwest` proxy, `RequestOrigin`, its redirect policy, the cookie jar and `cookie_service`. |
| [Navigation and webviews](navigation-and-webviews.md) | `webview_service`, `navigation_service`, `webview_security` and `ipc_listener_service`. |
| [System tray](tray.md) | `tray_service`, the tray popup webview and `tray_handlers`. |
| [Clipboard, downloads and assets](clipboard-downloads-assets.md) | `clipboard_service`, `download_service` and `asset_service`. |
| [RBAC](rbac.md) | `rbac_service` and the desktop Deny rules. |
| [Protocol and local folder](protocol-and-local-folder.md) | `protocol_service` and `local_folder_service`. |
| [Application state](state.md) | `AppState` and its five sub-states, field by field. |
| [Models](models.md) | Every struct in `models/` with its serde names and JSON examples. |
| [Commands, errors and config](commands-and-errors.md) | The single Tauri command, `AppError`, `debug_service`, `config.rs` constants. |
| [Rust test suite](testing.md) | How the tests are organised and how to run one. |

## Related

- [Architecture](../architecture/README.md): the webview model these services serve.
- [IPC](../ipc/README.md): how messages reach the handlers listed above.
- [Security](../security/README.md): why each check exists.
- [Webviews](../webviews/README.md): the JavaScript side that sends these topics.
