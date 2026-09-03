---
title: Porting map
sidebar_position: 11
---

# Porting map

Find, for every class of the Windows app, the Rust module or JavaScript file that took over its job in Passbolt Desktop.

Windows paths are relative to `passbolt-windows/passbolt/`, Tauri paths to this repository. "None" means the job is gone or not ported; the last column says which.

## Application and controller

| Windows | Job | Tauri | Notes |
|---|---|---|---|
| `App.xaml.cs` `App.OnLaunched` | Entry point, local folder init, frame | `src-tauri/src/main.rs` `main()` | No folder to prepare: index pages are generated in memory. |
| `App.xaml.cs` `App_UnhandledException` | Crash dialog | None | Not ported; release builds abort on panic. |
| `MainPage.xaml`, `MainPage.xaml.cs` | Two `WebView2` controls, event wiring | `services/webview_service.rs` `create_webviews`, `create_tray_popup` | Two windows instead of one page, plus the tray popup window. |
| `Controllers/MainController.cs` `LoadWebviews` | Start the webviews, set sources, subscribe events | `webview_service::create_webviews`, `ipc_listener_service` | |
| `MainController.BackgroundNavigationStarting` | Mode choice from the Credential Locker, trusted domain | `main.rs` `determine_initial_mode`, `state/navigation_state.rs` | |
| `MainController.SetWebviewSettings` | WebView2 hardening | `services/webview_security.rs` `harden`, `apply_windows_settings` | Windows (through `webview2-com`) and macOS done; Linux only logs. |
| `MainController.NewWindowRequested` | Block windows, open allowed links | `on_new_window` in `webview_service`, `navigation_service::handle_new_window_requested` | |
| `MainController.AllowNavigation`, `RenderedNavigationStarting` | Navigation guard, session expiry, MFA completion, `IsWebMessageEnabled` | `navigation_service::rendered_navigation_starting`, `background_navigation_starting` | `IsWebMessageEnabled` has no equivalent. |
| `MainController.AllowFrameNavigation` | Iframe guard (never subscribed) | CSP `default-src 'none'` and `frame-src` | |
| `MainController.WebResourceRequested` | Resource filter and HTTP proxy | `services/http_fetch_service.rs` via `passbolt.http.fetch`; CSP for the rest | Per-context filter not ported. |
| `MainController.WebMessageReceived` | Sender check, UUID and topic validation, dispatch | `ipc_listener_service::register_listeners` (one listener per channel), `RenderedTopicService::handle` (Rendered and the tray popup), `BackgroundTopicService::handle` | The channel name stands for the sender. |
| `MainController.BackgroundNavigationCompleted` | Send `passbolt.account.set-current` | `auth_service::send_account_kit` on `passbolt.background.listener-ready` | Sent when the listener exists. |

## Services

| Windows | Job | Tauri |
|---|---|---|
| `Services/WebviewService/WebviewService.cs` `GetApplicationConfiguration`, `GenerateWebviewUrl` | Host names, saved as `configuration` | `state/navigation_state.rs` UUIDs, `config::DOMAIN_SUFFIX`, `config::browser_origin`; not saved |
| `RenderedWebviewService`, `BackgroundWebviewService` `SetVirtualHost` | Virtual host mappings | `services/protocol_service.rs` (`passbolt://` handler) |
| `WebviewService.ClearBrowsingData` | Wipe the profile before import | None: storage is in memory |
| `WebviewOrchestratorService` | Ready flags | `NavigationState` `set_rendered_ready`, `set_background_ready`, `set_tray_ready`, `*_page_loaded` |
| `NavigationService/AbstractNavigationService.cs` | Regex allow list, `IsVirtualHost` | `navigation_service`, `webview_service::build_origin` |
| `RenderedNavigationService` `AllowMfaUrls`, `DisallowMfaUrls`, `CanOpenBrowser` | MFA URLs, external links | `NavigationState::set_mfa_active`, `mfa_service::is_mfa_url`, `navigation_service` `ALLOWED_EXTERNAL_PREFIXES`, `ALLOWED_EXTERNAL_EXACT`, `tauri-plugin-opener` |
| `BackgroundNavigationService` `IsAuthApplication`, `IsImportApplication`, `IsWorkspaceFromImportationApplication` | Detect mode from the URL | `NavigationState::get_mode` (`AppMode`) |
| `LocalFolder/LocalFolderService.cs` | Write index pages and CSP to disk | `services/local_folder_service.rs` `generate_index_html`, `generate_csp` |
| `HttpService/HttpService.cs` | Proxy, CORS, errors, resource filter | `services/http_fetch_service.rs`, `services/url_validation.rs` `is_trusted_origin` |
| `CredentialLockerService/CredentialLockerService.cs` | `PasswordVault` CRUD | `services/keyring_service.rs` `KeyringService`, `state/credential_cache.rs` |
| `MfaService/MfaService.cs` | MFA URLs, Duo | `services/mfa_service.rs` (`is_mfa_url`, `has_mfa_completed`, `build_mfa_url`); no Duo |
| `RbacService/RbacService.cs` `AddDesktopRbac` | Deny rules | `services/rbac_service.rs` `inject_desktop_denies` (without `Passkeys.configuration`) |
| `DownloadService/DownloadService.cs` | Save a data URL | `services/download_service.rs` |
| `LocalStorage/LocalStorageService.cs` | Unused | None |
| Clipboard code in `BackgroundTopic` | Clipboard write | `services/clipboard_service.rs` |
| None | | `auth_service.rs`, `account_service.rs`, `settings_service.rs`, `cookie_service.rs`, `asset_service.rs`, `key_validation.rs`: logic that lived inline in `BackgroundTopic` or did not exist |
| None | | `tray_service.rs`, `debug_service.rs`: new in passbolt-desktop |

## Messaging

| Windows | Job | Tauri |
|---|---|---|
| `Models/Messaging/IPC.cs` | Envelope | `models/ipc_message.rs` `IpcMessage` |
| `Models/Messaging/Messaging.cs` `Send` | Native to webview, registers the ID | `services/topics/handlers.rs` `forward_to_background`, `forward_to_rendered` |
| `Models/Messaging/AllowedTopics.cs` constants | Native topics | `src-tauri/src/config.rs` |
| `AllowedTopics` lists and `InitTopics` | Whitelist | `models/messaging.rs` `AllowedTopics` |
| `AllowedTopics` `requestIds`, `pendingRequests` | Request IDs, response interception | `state/ipc_state.rs`: `request_ids` tagged with a `WebviewOrigin`, `background_request_ids`, `pending_requests` |
| `Models/Messaging/Topics/*.cs` | Topic classes | `src-tauri/src/topics/*.rs` with `define_topics!` |
| `Models/Messaging/RequestId.cs` | `requestId` of the save-account payload | `account_service::save_account` reads `ipc.request_id` |
| `Models/Messaging/Webviews/WebviewTopic.cs` | Base class | None |
| `Models/Messaging/Webviews/BackgroundTopic.cs` | Background routing | `services/background_topic_service.rs`, `services/topics/background_handlers.rs` |
| `Models/Messaging/Webviews/RenderedTopic.cs` | Rendered routing | `services/rendered_topic_service.rs`, `services/topics/rendered_handlers.rs`; the same service routes the tray popup, with `services/topics/tray_handlers.rs` |
| `Utils/ListHelper.cs` `GetClassContantsToList` | Reflection over topic classes | `values()` generated by `define_topics!` |

## Models

| Windows | Tauri |
|---|---|
| `Models/CredentialLocker/AccountMetaData.cs`, `SecurityToken.cs` | `models/account_metadata.rs` (`AccountMetadata`, `SecurityToken`) |
| `AccountSecret.cs` | `models/account_secret.rs` |
| `AccountKit.cs` | The `passbolt.account.set-current` payload built by `auth_service::send_account_kit` |
| `ApplicationConfiguration.cs` | None: origins are not saved |
| `Theme.cs` | None: the theme is a field of `AccountMetadata` |
| `Models/Authentication/MfaAuthentication.cs` | `models/mfa_request.rs` `MfaRequest` |
| `Models/Authentication/LocalUserManager.cs`, `Models/User/UserOs.cs` | None: the keyring user name is `com.passbolt.desktop` |
| `Models/Cookies/CookiesManager.cs` | `state/cookie_state.rs` `CookieState` |
| `Models/Files/DownloadFile.cs` | `models/download_request.rs` |
| `Models/Rbac/RbacEntity.cs`, `RbacAction.cs` | `models/rbac_entry.rs` |
| `Models/LocalStorage/PassboltData.cs`, `PassboltConfig.cs` | None (unused in Windows too) |

## Utilities and exceptions

| Windows | Tauri |
|---|---|
| `Utils/SerializationHelper.cs` | `serde_json` |
| `Utils/UriBuilderHelper.cs` `IsSameOrigin` | `url_validation::is_trusted_origin` |
| `UriBuilderHelper.BuildHostUri` | `config::browser_url`, `config::to_navigation_url` |
| `Utils/StreamHelper.cs` | None (bodies are text) |
| `Exceptions/*.cs` | `src-tauri/src/error.rs` `AppError` |

## Only in Passbolt Desktop

The Windows app has no class for these: they came with passbolt-desktop.

| Tauri | Job |
|---|---|
| `src-tauri/src/services/tray_service.rs` | Tray icon, menu (**Open Passbolt**, **Lock**, **Quit**), popup toggle and placement |
| `webview_service::create_tray_popup`, `handle_rendered_window_event` | The quick access window; close and minimize to tray |
| `src-tauri/src/services/topics/tray_handlers.rs`, `src-tauri/src/topics/tray_topics.rs`, `quickaccess_topics.rs` | The popup's readiness, buffer, resize and topics |
| `src-tauri/capabilities/tray-popup.json` | The popup's permissions |
| `apps/rendered-webview/index-tray.js` | The popup's page: `ExtQuickAccess` of `passbolt-styleguide` |
| `src-tauri/src/utils/sync.rs` | Poison-free locks |
| `src-tauri/src/services/debug_service.rs` | Debug-only traces |

## Packaging, resources and tests

| Windows | Tauri |
|---|---|
| `Package.appxmanifest`, `passbolt-windows.csproj` | `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` |
| `Assets/*.png` | `src-tauri/icons/` |
| `Strings/*/Resources.resw` | None (window titles set in `webview_service::create_webviews`) |
| `Webviews/Background`, `Webviews/Rendered` | `apps/background-webview`, `apps/rendered-webview` |
| `passbolt-windows-tests/` (MSTest) | `src-tauri/tests/`, run in `.gitlab-ci.yml` |

## Related

- [The Windows app](windows-app-architecture.md)
- [JavaScript code reused](webview-code-reuse.md)
- [Services of Passbolt Desktop](../services/README.md)
