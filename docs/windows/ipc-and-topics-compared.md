---
title: IPC and topics compared
sidebar_position: 7
---

# IPC and topics compared

Compare the message passing of the Windows app and of Passbolt Desktop: transport, envelope, routing, whitelist, and the exact difference between their topic lists.

The Windows lists come from `passbolt/Models/Messaging/AllowedTopics.cs` and `passbolt/Models/Messaging/Topics/*.cs` in `passbolt-windows`; the Tauri lists from `src-tauri/src/config.rs` and `src-tauri/src/topics/*.rs`. The diff below was made by extracting every string constant on both sides.

## Transport

| | Previous Windows app | Tauri | Verdict and why |
|---|---|---|---|
| JS to native | `window.chrome.webview.postMessage(JSON.stringify(ipc))` | `emit('rendered-ipc-message', 'tray-ipc-message' or 'background-ipc-message', ipc)` from `@tauri-apps/api/event`, through the isolation iframe | **Changed**: the only portable channel in Tauri. |
| Native to JS | `CoreWebView2.PostWebMessageAsJson` | `app.emit_to(label, 'rendered-ipc-forward', 'tray-ipc-forward' or 'background-ipc-forward', ipc)`, spawned on the async runtime | **Changed**. |
| Who sent it | The `CoreWebView2` raising `WebMessageReceived`, checked against its virtual host | The channel name: one global listener per channel (`ipc_listener_service::register_listeners`) | **Regressed (to confirm)**: Tauri events carry no sender. See [Security](../security/README.md). |
| Off on foreign hosts | `IsWebMessageEnabled = IsVirtualHost(uri)` on every navigation | Capabilities bound to the window labels, no `remote` URLs | **Changed**: equivalent intent, different mechanism. |
| Delivery to a loading page | Posted at once | Buffered until ready (Rendered: `pending_messages`; tray popup: `pending_messages_tray`, storage updates only) or dropped with a warning (Background) | **Trade-off**: avoids WKWebView deadlocks, but a message to a loading Background is lost. |
| Concurrency | No limit | One request at a time per webview, others queued, 1 s slot timer (`IPCHandler.js`) | **Trade-off**: ordering is predictable; throughput is lower. |

## Envelope

| Field | Windows `IPC.cs` | Tauri `IpcMessage` (`models/ipc_message.rs`) |
|---|---|---|
| `topic` | `string`, `[Required]` | `String` |
| `status` | `string` | `Option<String>`, omitted when `None` |
| `message` | `object` | `Option<serde_json::Value>` |
| `requestId` | `string` | `Option<String>`; responses also carry it |
| `withMultipleParam` | `bool` | `bool`, kept for compatibility; the Tauri JS sends arguments as a JSON array instead |

Windows sanitized every incoming JSON with `SerializationHelper.SanitizeData` (removes `<script>` blocks and the word `require`). Tauri parses with `serde_json` and validates by type: **Changed**, the regex stripping could alter legitimate data (a secret containing `require`).

## Routing

| Step | Windows | Tauri |
|---|---|---|
| UUID check of `requestId` | In `MainController.WebMessageReceived`, both webviews | `RenderedTopicService` for Rendered; `BackgroundTopicService` drops unknown non-UUID topics |
| Whitelist | `AllowedTopics.IsTopicNameAllowed`, both webviews, then `RenderedTopic`'s own list | `is_allowed_from_rendered` for Rendered; Background's handler matches known topics or a claimed request ID |
| Response from Background | Any ID in the shared `requestIds` list | `state.ipc.claim_response`: only IDs Rendered or the tray popup registered |
| Response from Rendered | Any ID in the same list | `proceed_background_request_id`: only IDs Background registered (passphrase prompt, move strategy) |
| Expiry | None | 30 minutes (`REQUEST_ID_TTL_SECONDS` in `state/ipc_state.rs`) |
| RBAC rewrite | `pendingRequests` + `RbacService.AddDesktopRbac` | `add_pending_request` + `rbac_service::inject_desktop_denies` |
| Buffer while Rendered boots | `pendingMessages`, buffered **and** forwarded | `pending_messages`, buffered **or** forwarded |

Verdict: **Improved**. Splitting the request IDs by direction and claiming responses closes paths where one webview could answer its own request or replay an answer.

## The native topics

Windows declares 15 in `AllowedTopics.cs`, Tauri 21 in `config.rs`.

| Topic | Windows | Tauri | Verdict |
|---|---|---|---|
| `passbolt.background.is-ready` | Handshake, import answer, passphrase hand-over | Same (`handle_background_ready`) | Changed |
| `passbolt.rendered.is-ready` | Handshake, drains the buffer | Same (`handle_rendered_ready`) | Changed |
| `passbolt.background.store-passphrase` | Sent by C# | Sent by Rust, reserved | Improved |
| `passbolt.background.authentication-error` | Rolls back the import | `account_service::rollback_import`, reserved | Improved |
| `passbolt.background.set-theme`, `set-locale`, `set-security-token` | Writes `account-metadata` | `settings_service::apply_vault_write`, then forwarded to Rendered | Changed |
| `passbolt.background.rotate-private-key` | Writes `account-secret` | Checked, written, cache refreshed | Improved |
| `passbolt.background.download-file` | `DownloadService` | `download_service` | Improved (sanitized name) |
| `passbolt.background.get-cookie` | `CookiesManager` | `cookie_service::get_cookie` | Changed |
| `passbolt.auth.after-logout` | Forwarded to Rendered | Sets mode to auth, then forwarded | Improved |
| `passbolt.tab.reload` | `Reload()` both webviews | `navigate_to_current_mode`: router paths are not real files under `passbolt://` | Changed |
| `passbolt.background.clipboard-set-text` | Windows clipboard, no history, no roaming | `arboard` | Regressed on Windows |
| `passbolt.error` | Listed, no handler | Listed, reserved, no handler | Changed |
| `passbolt.background.import` | Declared, not listed | Listed, reserved, no handler | Changed |
| `passbolt.background.listener-ready` | None | Triggers `send_account_kit` | Improved: the kit is sent when the listener exists, not on `NavigationCompleted` |
| `passbolt.account.set-current` | Sent by `Messaging.Send`, hard-coded string | Constant, reserved | Changed |
| `passbolt.background.save-account` | In `AuthImportTopics` | In `auth_import_topics` and `config.rs`, reserved | Improved |
| `passbolt.clipboard.copy` | In `ClipboardTopics`, no C# handler | Handled natively, like `clipboard-set-text` | Improved |
| `passbolt.http.fetch` | None (requests were intercepted) | The HTTP proxy | Changed |
| `passbolt.rendered.asset-fetch` | None (locales on `rendered.dist`) | Locale files over IPC (`asset_service`) | Changed |

## Topic modules

| Windows class (`Topics/*.cs`) | Count | Tauri module (`topics/*.rs`) | Count |
|---|---|---|---|
| `AccountRecoveryTopics` | 6 | `account_recovery_topics` | 6 |
| `AccountTopics` | 1 | `account_topics` | 1 |
| `ActionLogsTopics` | 1 | `action_logs_topics` | 1 |
| `AuthImportTopics` | 5 | `auth_import_topics` | 5 |
| `AuthenticationTopics` | 10 | `authentication_topics` | 13 |
| `ClipboardTopics` | 3 | `clipboard_topics` | 3 |
| `CommentTopics` | 3 | `comment_topics` | 3 |
| `FavoriteTopics` | 2 | `favorite_topics` | 2 |
| `FolderTopics` | 3 | `folder_topics` | 8 |
| `GroupTopics` | 6 | `group_topics` | 7 |
| `ImportExportTopics` | 3 | `import_export_topics` | 3 |
| `KeyringTopics` | 7 | `keyring_topics` | 6 |
| `LocalStorageTopics` | 6 | `locale_storage_topics` (`LocalStorageTopics`) | 6 |
| `LocaleTopics` | 2 | `locale_topics` | 2 |
| `MetadataTopics` | 3 | `metadata_topics` | 4 |
| `MfaTopics` | 16 | `mfa_topics` | 10 |
| `PasskeyTopics` | 2 | none | 0 |
| `PasswordExpiryTopics` | 2 | `password_expiry_topics` | 2 |
| `PasswordGeneratorTopics` | 1 | `password_generator_topics` | 1 |
| `PasswordPoliciesTopics` | 4 | `password_policies_topics` | 5 |
| `PermissionTopics` (file `PermissionEvents.cs`) | 2 | `permission_topics` | 1 |
| `PownedPasswordTopics` | 1 | `powned_password_topics` | 1 |
| `ProgressTopics` | 4 | `progress_topics` | 4 |
| `RbacTopics` | 1 | `rbac_topics` | 1 |
| `ResourceTopics` | 10 | `resource_topics` | 11 |
| `ResourceTypeTopics` | 3 | `resource_type_topics` | 1 |
| `RoleTopics` | 2 | `role_topics` | 2 |
| `SecretHistoryTopics` | 3 | `secret_history_topics` | 4 |
| `SecretTopics` | 2 | `secret_topics` | 2 |
| `SettingTopics` | 4 | `settings_topics` | 4 |
| `ShareTopics` | 3 | `share_topics` | 4 |
| `TagTopics` | 5 | `tag_topics` | 5 |
| `ThemeTopics` | 2 | `theme_topics` | 2 |
| `UserTopics` | 12 | `user_topics` | 11 |
| none | 0 | `quickaccess_topics` | 2 |
| none | 0 | `remember_me_topics` | 1 |
| none | 0 | `sso_topics` | 1 |
| none | 0 | `tray_topics` | 8 |

Counting the native constants, Windows has 154 distinct topic strings and Tauri 172; 136 are common. The 17 strings passbolt-desktop added (tray, quick access, SSO, remember-me and four extension topics) are all absent from the Windows lists. `passbolt.password-generator.settings` is declared twice on both sides (`PasswordGeneratorTopics.GET_SETTINGS` and `SettingTopics.PASSWORD_GENERATOR_SETTINGS`).

## Topics only in the Windows app

All 18 come from the extension releases the Windows app was aligned with after the fork (5.14 to 5.18, commits `PB-53542` and `PB-55438` among others). They are **Regressed** until the Tauri app moves to the same extension version.

| Topic | Windows constant |
|---|---|
| `passbolt.groups.find-by-ids-for-share` | `GroupTopics.FIND_BY_IDS_FOR_SHARE` |
| `passbolt.keyring.sync` | `KeyringTopics.SYNC` |
| `passbolt.mfa-setup.abort-webauthn-ceremony` | `MfaTopics.ABORT_WEBAUTHN_CEREMONY` |
| `passbolt.mfa-setup.begin-webauthn-ceremony` | `MfaTopics.BEGIN_WEBAUTHN_CEREMONY` |
| `passbolt.mfa-setup.delete-webauthn-credential` | `MfaTopics.DELETE_WEBAUTHN_CREDENTIAL` |
| `passbolt.mfa-setup.finish-webauthn-ceremony` | `MfaTopics.FINISH_WEBAUTHN_CEREMONY` |
| `passbolt.mfa-setup.get-webauthn-credentials` | `MfaTopics.GET_WEBAUTHN_CREDENTIALS` |
| `passbolt.mfa-setup.get-webauthn-settings` | `MfaTopics.GET_WEBAUTHN_SETTINGS` |
| `passbolt.passkey.get-verification-preference` | `PasskeyTopics.GET_VERIFICATION_PREFERENCE` |
| `passbolt.passkey.update-verification-preference` | `PasskeyTopics.UPDATE_VERIFICATION_PREFERENCE` |
| `passbolt.permissions.find-by-ids-for-share` | `PermissionTopics.FIND_BY_IDS_FOR_SHARE` |
| `passbolt.resource-type.find-all-by-deleted-and-non-deleted` | `ResourceTypeTopics.FIND_ALL_BY_DELETED_AND_NON_DELETED` |
| `passbolt.resource-types.update-all-deleted-status` | `ResourceTypeTopics.UPDATE_ALL_DELETED_STATUS` |
| `passbolt.resources.reset-grid-setting` | `ResourceTopics.RESET_GRID_SETTING` |
| `passbolt.site-settings.find-and-update` | `SettingTopics.FIND_AND_UPDATE` |
| `passbolt.site-settings.get-or-find` | `SettingTopics.GET` |
| `passbolt.user-settings.get-legacy-user-settings` | `UserTopics.GET_LEGACY_USER_SETTINGS` |
| `passbolt.users.get-by-ids` | `UserTopics.GET_BY_IDS` |

## Topics only in the Tauri app

Three groups. The native topics are new by design. The topics of the tray popup came with passbolt-desktop. The others are topics the Windows app removed while aligning with newer extensions (for example `passbolt.groups.find-all` and `passbolt.share.get-folders` disappeared in `PB-55438`, `passbolt.organization-settings.get` in `PB-53542`), or desktop additions of the Tauri app.

| Topic | Tauri constant | Kind |
|---|---|---|
| `passbolt.account.set-current` | `config::ACCOUNT_SET_CURRENT` | Native; a hard-coded string in Windows |
| `passbolt.background.listener-ready` | `config::BACKGROUND_LISTENER_READY` | Native, new |
| `passbolt.http.fetch` | `config::BACKGROUND_HTTP_FETCH` | Native, new |
| `passbolt.rendered.asset-fetch` | `config::RENDERED_ASSET_FETCH` | Native, new |
| `passbolt.desktop.authenticate` | `AuthenticationTopics::DESKTOP_AUTHENTICATE_DESKTOP` | Desktop sign-in listened by `apps/background-webview/src/events/authEvents.js`; absent from the Windows lists |
| `passbolt.users.update-avatar` | `UserTopics::UPDATE_AVATAR` | Tauri addition (avatar upload is denied by RBAC anyway) |
| `passbolt.user-passphrase-policies.save` | `PasswordPoliciesTopics::POLICIES_SAVE_USER_SETTINGS` | Tauri addition |
| `passbolt.secret-revisions.save-settings` | `SecretHistoryTopics::SAVE_SETTINGS` | Tauri addition |
| `passbolt.folders.create` | `FolderTopics::CREATE` | Not in the current Windows lists |
| `passbolt.folders.delete` | `FolderTopics::DELETE` | Not in the current Windows lists |
| `passbolt.folders.move-by-id` | `FolderTopics::OPEN_DIALOG` | Not in the current Windows lists |
| `passbolt.folders.move-strategy.request` | `FolderTopics::MOVE_STRATEGY_REQUEST` | Prompt answered by Rendered |
| `passbolt.folders.update-local-storage` | `FolderTopics::UPDATE_LOCALSTORAGE` | Not in the current Windows lists |
| `passbolt.groups.find-all` | `GroupTopics::FINDALL` | Removed from Windows in 5.17 alignment |
| `passbolt.groups.update-local-storage` | `GroupTopics::UPDATE_LOCALESTORAGE` | Not in the current Windows lists |
| `passbolt.organization-settings.get` | `SettingTopics::GET` | Removed from Windows in 5.14 alignment |
| `passbolt.resources.find-all-by-ids-for-display-permissions` | `ResourceTopics::FIND_ALL_BY_IDS_FOR_DISPLAY_PERMISSIONS` | Not in the current Windows lists |
| `passbolt.resources.update-local-storage-by-folder-parent-id` | `ResourceTopics::RESOURCES_UPDATE_LOCAL_STORAGE_BY_FOLDER_PARENT_ID` | Not in the current Windows lists |
| `passbolt.share.get-folders` | `ShareTopics::GET_FOLDERS` | Removed from Windows in 5.17 alignment |
| `passbolt.auth.check-status` | `AuthenticationTopics::CHECK_STATUS` | Tray popup, listened in auth mode by `authEvents.js` |
| `passbolt.auth.is-mfa-required` | `AuthenticationTopics::IS_MFA_REQUIRED` | Tray popup sign-in |
| `passbolt.metadata-key.trust-confirm` | `MetadataTopics::METADATA_KEY_TRUST_CONFIRM` | passbolt-desktop addition |
| `passbolt.addon.is-configured` | `SettingTopics::IS_CONFIGURED` | passbolt-desktop addition |
| `passbolt.quickaccess.update-window-height` | `QuickAccessTopics::UPDATE_WINDOW_HEIGHT` | Tray popup; Rust resizes the window |
| `passbolt.quickaccess.prepare-resource` | `QuickAccessTopics::PREPARE_RESOURCE` | Tray popup; stubbed in Background |
| `passbolt.remember-me.get-user-latest-choice` | `RememberMeTopics::GET_USER_LATEST_CHOICE` | Tray popup sign-in, `RememberMeEvents` |
| `passbolt.sso.get-local-configured-provider` | `SsoTopics::GET_LOCAL_CONFIGURED_PROVIDER` | Tray popup; stubbed with `null` in Background |
| `passbolt.tray.is-ready`, `passbolt.tray.show-main-window`, `passbolt.tray.hide-popup` | `TrayTopics::IS_READY`, `SHOW_MAIN_WINDOW`, `HIDE_POPUP` | Tray popup, answered by Rust |
| `passbolt.tray.show-popup`, `passbolt.tray.lock-session` | `TrayTopics::SHOW_POPUP`, `LOCK_SESSION` | Declared, not handled |
| `passbolt.tabs.open-website-getting-started-page`, `passbolt.tabs.open-trusted-domain`, `passbolt.active-tab.close` | `TrayTopics::OPEN_GETTING_STARTED`, `OPEN_TRUSTED_DOMAIN`, `ACTIVE_TAB_CLOSE` | Browser-tab topics of `ExtQuickAccess`, answered by Rust |

:::note
The plan `plans/elegant-painting-origami.md` of the Tauri repository listed differences found at an earlier point; most have been fixed since (`passbolt.error`, `passbolt.tab.reload`, `passbolt.http.fetch` in the native list...). The tables above reflect the code as it is now.
:::

## Related

- [Windows app messaging](windows-app-messaging.md)
- [Security model compared](security-compared.md)
- [IPC of Passbolt Desktop](../ipc/README.md)
