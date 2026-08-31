---
title: Topic catalog
sidebar_position: 10
---

# Topic catalog

This page lists every topic string the Rust side knows, grouped by module, with what Rust does with it.

## How to read the tables

- The 37 module sections hold the 153 entries declared with `define_topics!` in `src-tauri/src/topics/`. The last section holds the 21 native constants of `src-tauri/src/config.rs`. Together they make the 171 distinct topics of the `AllowedTopics` whitelist.
- **Forwarded to Background** means: when Rendered or the tray sends it, Rust checks it against the whitelist, registers its `requestId` with the origin, and forwards it unchanged. Background answers with the request ID as topic, and Rust sends the answer back to the webview that asked.
- **Reserved** means neither Rendered nor the tray may send it (`is_allowed_from_rendered` refuses it). See [Rendered and tray to Background](rendered-to-background.md).
- **From Background** describes what `BackgroundTopicService` does when Background sends it. A topic with no such note is dropped when Background sends it without being a response. See [Background to Rendered](background-to-rendered.md).
- A topic is only useful if a listener exists for it in Background (the extension or `apps/background-webview/src/events/`), in Rendered or in the tray. The catalog lists what Rust allows, not what each mode listens to: the import and auth modes register far fewer listeners than the workspace.

## Account recovery

`src-tauri/src/topics/account_recovery_topics.rs`, struct `AccountRecoveryTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_USER_REQUESTS` | `passbolt.account-recovery.get-user-requests` | Forwarded to Background. |
| `GET_ORGANIZATION_POLICY` | `passbolt.account-recovery.get-organization-policy` | Forwarded to Background. |
| `REVIEW_REQUEST` | `passbolt.account-recovery.review-request` | Forwarded to Background. |
| `GET_REQUEST` | `passbolt.account-recovery.get-request` | Forwarded to Background. |
| `VALIDATE_ORGANIZATION_PRIVATE_KEY` | `passbolt.account-recovery.validate-organization-private-key` | Forwarded to Background. |
| `HAS_POSTPONED_USER_SETTING_INVITATION` | `passbolt.account-recovery.has-user-postponed-user-setting-invitation` | Forwarded to Background. |

## Account

`src-tauri/src/topics/account_topics.rs`, struct `AccountTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_ACCOUNT` | `passbolt.account.get` | Forwarded to Background. |

## Action logs

`src-tauri/src/topics/action_logs_topics.rs`, struct `ActionLogsTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ALL` | `passbolt.actionlogs.find-all-for` | Forwarded to Background. |

## Account kit import

`src-tauri/src/topics/auth_import_topics.rs`, struct `AuthImportTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `VALIDATE_ACCOUNT_KIT` | `passbolt.background.verify-account-kit` | Forwarded to Background. |
| `VERIFY_PASSPHRASE` | `passbolt.auth-import.verify-passphrase` | Forwarded to Background. |
| `IMPORT_ACCOUNT` | `passbolt.auth-import.import-account` | Forwarded to Background. |
| `SAVE_ACCOUNT` | `passbolt.background.save-account` | Reserved. From Background: Rust writes the account to the keyring. Also `config::SAVE_ACCOUNT`. |
| `IMPORT_SIGN_IN` | `passbolt.auth-import.sign-in` | Forwarded to Background. |

## Authentication

`src-tauri/src/topics/authentication_topics.rs`, struct `AuthenticationTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `VERIFY_PASSPHRASE` | `passbolt.auth.verify-passphrase` | Forwarded to Background. |
| `DESKTOP_AUTHENTICATE` | `passbolt.auth.login` | Forwarded to Background. |
| `AFTER_LOGIN` | `passbolt.auth.after-login` | Reserved. From Background: Rust caches the passphrase and switches to the workspace. |
| `IS_AUTHENTICATED` | `passbolt.auth.is-authenticated` | Forwarded to Background. |
| `CHECK_STATUS` | `passbolt.auth.check-status` | Forwarded to Background. |
| `VERIFY_SERVER` | `passbolt.auth.verify-server-key` | Forwarded to Background. |
| `GET_SERVER_KEY` | `passbolt.auth.get-server-key` | Forwarded to Background. |
| `SET_SERVER_KEY` | `passbolt.auth.replace-server-key` | Forwarded to Background. |
| `LOG_OUT` | `passbolt.auth.logout` | From Rendered or the tray: forwarded. From Background: Rust clears the cookies and goes to the auth mode. |
| `POST_LOGIN_REDIRECT` | `passbolt.auth.post-login-redirect` | Forwarded to Background. |
| `REQUIRE_MFA` | `passbolt.auth.redirect-to-mfa` | Reserved. From Background: Rust hides the tray popup and navigates Rendered to the MFA page. |
| `IS_MFA_REQUIRED` | `passbolt.auth.is-mfa-required` | Forwarded to Background. |
| `DESKTOP_AUTHENTICATE_DESKTOP` | `passbolt.desktop.authenticate` | Forwarded to Background. |

## Clipboard

`src-tauri/src/topics/clipboard_topics.rs`, struct `ClipboardTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `CLIPBOARD_COPY_TEMPORARILY_EVENT` | `passbolt.clipboard.copy-temporarily` | Forwarded to Background. |
| `CLIPBOARD_COPY_EVENT` | `passbolt.clipboard.copy` | From Rendered or the tray: forwarded. From Background: Rust writes the system clipboard. Also `config::BACKGROUND_CLIPBOARD`. |
| `CLIPBOARD_CANCEL_FLUSH_EVENT` | `passbolt.clipboard.cancel-content-flush` | Forwarded to Background. |

## Comments

`src-tauri/src/topics/comment_topics.rs`, struct `CommentTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ALL_BY_RESSOURCE` | `passbolt.comments.find-all-by-resource` | Forwarded to Background. |
| `CREATE` | `passbolt.comments.create` | Forwarded to Background. |
| `DELETE` | `passbolt.comments.delete` | Forwarded to Background. |

## Favorites

`src-tauri/src/topics/favorite_topics.rs`, struct `FavoriteTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `ADD` | `passbolt.favorite.add` | Forwarded to Background. |
| `DELETE` | `passbolt.favorite.delete` | Forwarded to Background. |

## Folders

`src-tauri/src/topics/folder_topics.rs`, struct `FolderTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `CREATE` | `passbolt.folders.create` | Forwarded to Background. |
| `UPDATE` | `passbolt.folders.update` | Forwarded to Background. |
| `DELETE` | `passbolt.folders.delete` | Forwarded to Background. |
| `OPEN_DIALOG` | `passbolt.folders.move-by-id` | Forwarded to Background. |
| `UPDATE_LOCALSTORAGE` | `passbolt.folders.update-local-storage` | Forwarded to Background. |
| `SELECT_AND_SCROLL_TO` | `passbolt.folders.select-and-scroll-to` | Forwarded to Background. |
| `MOVE_STRATEGY_REQUEST` | `passbolt.folders.move-strategy.request` | From Rendered or the tray: forwarded. From Background: a request to the user, relayed to Rendered only; the answer of Rendered is routed back once. |
| `FIND_DETAILS` | `passbolt.folders.find-details` | Forwarded to Background. |

## Groups

`src-tauri/src/topics/group_topics.rs`, struct `GroupTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `UPDATE_LOCALESTORAGE` | `passbolt.groups.update-local-storage` | Forwarded to Background. |
| `FINDALL` | `passbolt.groups.find-all` | Forwarded to Background. |
| `CREATE` | `passbolt.groups.create` | Forwarded to Background. |
| `UPDATE` | `passbolt.groups.update` | Forwarded to Background. |
| `DELETE` | `passbolt.groups.delete` | Forwarded to Background. |
| `DELETE_DRY_RUN` | `passbolt.groups.delete-dry-run` | Forwarded to Background. |
| `FIND_MY_GROUPS` | `passbolt.groups.find-my-groups` | Forwarded to Background. |

## Import and export

`src-tauri/src/topics/import_export_topics.rs`, struct `ImportExportTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `EXPORT` | `passbolt.export-resources.export-to-file` | Forwarded to Background. |
| `IMPORT` | `passbolt.import-resources.import-file` | Forwarded to Background. |
| `EXPORT_POLICIES_GET` | `passbolt.export-policies.get` | Forwarded to Background. |

## Keyring

`src-tauri/src/topics/keyring_topics.rs`, struct `KeyringTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_PUBLIC_KEY_INFO_BY_USER` | `passbolt.keyring.get-public-key-info-by-user` | Forwarded to Background. |
| `GET_KEY_INFO` | `passbolt.keyring.get-key-info` | Forwarded to Background. |
| `DOWNLOAD_MY_PRIVATE_KEY` | `passbolt.keyring.download-my-private-key` | Forwarded to Background. |
| `DOWNLOAD_MY_PUBLIC_KEY` | `passbolt.keyring.download-my-public-key` | Forwarded to Background. |
| `CHECK_PASSPHRASE` | `passbolt.keyring.private.checkpassphrase` | Forwarded to Background. |
| `GET_PRIVATE_KEY` | `passbolt.keyring.get-private-key` | Forwarded to Background. |

## Storage sync

`src-tauri/src/topics/locale_storage_topics.rs`, struct `LocalStorageTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `BACKGROUND_LOCALSTORAGE_UPDATE` | `passbolt.background.localstorage-update` | Reserved. From Background: relayed to Rendered and the tray as `passbolt.rendered.localstorage-update`. |
| `BACKGROUND_LOCALSTORAGE_CLEAR` | `passbolt.background.localstorage-clear` | Reserved. From Background: relayed to Rendered and the tray as `passbolt.rendered.localstorage-clear`. |
| `BACKGROUND_LOCALSTORAGE_DELETE` | `passbolt.background.localstorage-delete` | Reserved. From Background: relayed to Rendered and the tray as `passbolt.rendered.localstorage-delete`. |
| `RENDERED_LOCALSTORAGE_UPDATE` | `passbolt.rendered.localstorage-update` | Sent by Rust to Rendered and the tray, renamed from the `passbolt.background.*` topic. Not reserved: from Rendered or the tray, forwarded. |
| `RENDERED_LOCALSTORAGE_CLEAR` | `passbolt.rendered.localstorage-clear` | Sent by Rust to Rendered and the tray, renamed from the `passbolt.background.*` topic. Not reserved: from Rendered or the tray, forwarded. |
| `RENDERED_LOCALSTORAGE_DELETE` | `passbolt.rendered.localstorage-delete` | Sent by Rust to Rendered and the tray, renamed from the `passbolt.background.*` topic. Not reserved: from Rendered or the tray, forwarded. |

## Locale

`src-tauri/src/topics/locale_topics.rs`, struct `LocaleTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET` | `passbolt.locale.get` | Forwarded to Background. |
| `UPDATE_USER_LOCALE` | `passbolt.locale.update-user-locale` | Forwarded to Background. |

## Metadata

`src-tauri/src/topics/metadata_topics.rs`, struct `MetadataTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_OR_FIND_METADATA_TYPES_SETTINGS` | `passbolt.metadata.get-or-find-metadata-types-settings` | Forwarded to Background. |
| `SHARE_MISSING_METADATA_PRIVATE_KEYS_WITH_USER` | `passbolt.metadata.share-missing-metadata-private-keys-with-user` | Forwarded to Background. |
| `GET_OR_FIND_METADATA_KEYS_SETTINGS` | `passbolt.metadata.get-or-find-metadata-keys-settings` | Forwarded to Background. |
| `METADATA_KEY_TRUST_CONFIRM` | `passbolt.metadata-key.trust-confirm` | Forwarded to Background. |

## Multi-factor authentication

`src-tauri/src/topics/mfa_topics.rs`, struct `MfaTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `HAS_POSPONE_MFA_INVITATION` | `passbolt.mfa-policy.has-user-postponed-user-setting-invitation` | Forwarded to Background. |
| `POSPONE_MFA_INVITATION` | `passbolt.mfa-policy.postpone-user-setting-invitation` | Forwarded to Background. |
| `GET_POLICY` | `passbolt.mfa-policy.get-policy` | Forwarded to Background. |
| `GET_MFA_SETTINGS` | `passbolt.mfa-policy.get-mfa-settings` | Forwarded to Background. |
| `VERIFY_PROVIDER` | `passbolt.mfa-setup.verify-provider` | Forwarded to Background. |
| `REMOVE_TOTP` | `passbolt.mfa-setup.remove-provider` | Forwarded to Background. |
| `VERIFY_TOTP_CODE` | `passbolt.mfa-setup.verify-totp-code` | Forwarded to Background. |
| `VERIFY_YUBIKEY_CODE` | `passbolt.mfa-setup.verify-yubikey-code` | Forwarded to Background. |
| `GET_MFA_SETUP_TOTP_CODE` | `passbolt.mfa-setup.get-totp-code` | Forwarded to Background. |
| `DISABLE_MFA_FOR_USER` | `passbolt.mfa.disable-for-user` | Forwarded to Background. |

## Password expiry

`src-tauri/src/topics/password_expiry_topics.rs`, struct `PasswordExpiryTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND` | `passbolt.password-expiry.get-or-find` | Forwarded to Background. |
| `SET` | `passbolt.resources.set-expiration-date` | Forwarded to Background. |

## Password generator

`src-tauri/src/topics/password_generator_topics.rs`, struct `PasswordGeneratorTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_SETTINGS` | `passbolt.password-generator.settings` | Declared twice, see `SettingTopics::PASSWORD_GENERATOR_SETTINGS`. Forwarded to Background. |

## Password policies

`src-tauri/src/topics/password_policies_topics.rs`, struct `PasswordPoliciesTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `POLICIES_GET` | `passbolt.password-policies.get` | Forwarded to Background. |
| `POLICIES_SAVE` | `passbolt.password-policies.save` | Forwarded to Background. |
| `POLICIES_GET_ADMIN_SETTINGS` | `passbolt.password-policies.get-admin-settings` | Forwarded to Background. |
| `POLICIES_GET_USER_SETTINGS` | `passbolt.user-passphrase-policies.find` | Forwarded to Background. |
| `POLICIES_SAVE_USER_SETTINGS` | `passbolt.user-passphrase-policies.save` | Forwarded to Background. |

## Permissions

`src-tauri/src/topics/permission_topics.rs`, struct `PermissionTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ACO_PERMISSIONS_FOR_DISPLAY` | `passbolt.permissions.find-aco-permissions-for-display` | Forwarded to Background. |

## Pwned passwords

`src-tauri/src/topics/powned_password_topics.rs`, struct `PownedPasswordTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `CHECK` | `passbolt.secrets.powned-password` | Forwarded to Background. |

## Progress dialog

`src-tauri/src/topics/progress_topics.rs`, struct `ProgressTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `PROGRESSOPENDIALOG` | `passbolt.progress.open-progress-dialog` | From Rendered or the tray: forwarded. From Background: relayed to Rendered. |
| `PROGRESSUPDATEGOALS` | `passbolt.progress.update-goals` | From Rendered or the tray: forwarded. From Background: relayed to Rendered. |
| `PROGRESSCLOSEDIALOG` | `passbolt.progress.close-progress-dialog` | From Rendered or the tray: forwarded. From Background: relayed to Rendered. |
| `PROGRESSUPDATE` | `passbolt.progress.update` | From Rendered or the tray: forwarded. From Background: relayed to Rendered. |

## Quick access

`src-tauri/src/topics/quickaccess_topics.rs`, struct `QuickAccessTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `UPDATE_WINDOW_HEIGHT` | `passbolt.quickaccess.update-window-height` | Sent by the tray with `port.emit` (`ManageQuickAccessMode`). Rust resizes the `tray-popup` window to the height in `message`. Not forwarded, no answer. |
| `PREPARE_RESOURCE` | `passbolt.quickaccess.prepare-resource` | Forwarded to Background. `main-auth.js` and `main-workspace.js` answer with an empty resource, since there is no browser tab to read from. |

## RBAC

`src-tauri/src/topics/rbac_topics.rs`, struct `RbacTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ME` | `passbolt.rbacs.find-me` | From Rendered or the tray: forwarded, and the response gets the desktop deny rules. |

## Remember me

`src-tauri/src/topics/remember_me_topics.rs`, struct `RememberMeTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_USER_LATEST_CHOICE` | `passbolt.remember-me.get-user-latest-choice` | Forwarded to Background. Answered in the auth mode by `RememberMeEvents` of the extension. |

## Resources

`src-tauri/src/topics/resource_topics.rs`, struct `ResourceTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ALL_IDS_BY_IS_SHARED_WITH_GROUP` | `passbolt.resources.find-all-ids-by-is-shared-with-group` | Forwarded to Background. |
| `UPDATE_LOCALSTORAGE` | `passbolt.resources.update-local-storage` | Forwarded to Background. |
| `UPDATE` | `passbolt.resources.update` | Forwarded to Background. |
| `CREATE` | `passbolt.resources.create` | Forwarded to Background. |
| `DELETE_ALL` | `passbolt.resources.delete-all` | Forwarded to Background. |
| `GET_GRID_SETTING` | `passbolt.resources.get-grid-setting` | Forwarded to Background. |
| `SET_GRID_SETTING` | `passbolt.resources.set-grid-setting` | Forwarded to Background. |
| `FIND_DETAILS` | `passbolt.resources.find-details` | Forwarded to Background. |
| `FIND_ALL_BY_IDS_FOR_DISPLAY_PERMISSIONS` | `passbolt.resources.find-all-by-ids-for-display-permissions` | Forwarded to Background. |
| `MOVE_BY_IDS` | `passbolt.resources.move-by-ids` | Forwarded to Background. |
| `RESOURCES_UPDATE_LOCAL_STORAGE_BY_FOLDER_PARENT_ID` | `passbolt.resources.update-local-storage-by-folder-parent-id` | Forwarded to Background. |

## Resource types

`src-tauri/src/topics/resource_type_topics.rs`, struct `ResourceTypeTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_OR_FIND_RESOURCE_TYPES` | `passbolt.resource-type.get-or-find-all` | Forwarded to Background. |

## Roles

`src-tauri/src/topics/role_topics.rs`, struct `RoleTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_ALL` | `passbolt.role.get-all` | Forwarded to Background. |
| `UPDATE_LOCAL_STORAGE` | `passbolt.role.update-local-storage` | Forwarded to Background. |

## Secret history

`src-tauri/src/topics/secret_history_topics.rs`, struct `SecretHistoryTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_SETTINGS` | `passbolt.secret-revisions.find-settings` | Forwarded to Background. |
| `SAVE_SETTINGS` | `passbolt.secret-revisions.save-settings` | Forwarded to Background. |
| `DELETE_SETTINGS` | `passbolt.secret-revisions.delete-settings` | Forwarded to Background. |
| `FIND_ALL_BY_RESOURCE_ID_FOR_DISPLAY` | `passbolt.secret-revisions.find-all-by-resource-id-for-display` | Forwarded to Background. |

## Secrets

`src-tauri/src/topics/secret_topics.rs`, struct `SecretTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `DECRYPT_SECRET` | `passbolt.secret.find-by-resource-id` | Forwarded to Background. |
| `PASSPHRASE_REQUEST` | `passbolt.passphrase.request` | From Rendered or the tray: forwarded. From Background: a request to the user, relayed to Rendered only; the answer of Rendered is routed back once. |

## Settings

`src-tauri/src/topics/settings_topics.rs`, struct `SettingTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET` | `passbolt.organization-settings.get` | Forwarded to Background. |
| `GET_VERSION` | `passbolt.addon.get-version` | Forwarded to Background. |
| `IS_CONFIGURED` | `passbolt.addon.is-configured` | Forwarded to Background. |
| `PASSWORD_GENERATOR_SETTINGS` | `passbolt.password-generator.settings` | Declared twice, see `PasswordGeneratorTopics::GET_SETTINGS`. Forwarded to Background. |

## Sharing

`src-tauri/src/topics/share_topics.rs`, struct `ShareTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_FOLDERS` | `passbolt.share.get-folders` | Forwarded to Background. |
| `SAVE_RESOURCES` | `passbolt.share.resources.save` | Forwarded to Background. |
| `SAVE_FOLDERS` | `passbolt.share.folders.save` | Forwarded to Background. |
| `SEARCH_AROS` | `passbolt.share.search-aros` | Forwarded to Background. |

## SSO

`src-tauri/src/topics/sso_topics.rs`, struct `SsoTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `GET_LOCAL_CONFIGURED_PROVIDER` | `passbolt.sso.get-local-configured-provider` | Forwarded to Background. `main-auth.js` answers `null`: SSO is not supported on desktop. |

## Tags

`src-tauri/src/topics/tag_topics.rs`, struct `TagTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ALL` | `passbolt.tags.find-all` | Forwarded to Background. |
| `ADD` | `passbolt.tags.add-resources-tag` | Forwarded to Background. |
| `UPDATE` | `passbolt.tags.update` | Forwarded to Background. |
| `DELETE` | `passbolt.tags.delete` | Forwarded to Background. |
| `UPDATE_RESOURCE_TAGS` | `passbolt.tags.update-resource-tags` | Forwarded to Background. |

## Themes

`src-tauri/src/topics/theme_topics.rs`, struct `ThemeTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_ALL` | `passbolt.themes.find-all` | Forwarded to Background. |
| `CHANGE` | `passbolt.themes.change` | Forwarded to Background. |

## Tray

`src-tauri/src/topics/tray_topics.rs`, struct `TrayTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `SHOW_MAIN_WINDOW` | `passbolt.tray.show-main-window` | Rust unminimizes, shows and focuses the main window. Not forwarded, no answer. |
| `LOCK_SESSION` | `passbolt.tray.lock-session` | No arm in `RenderedTopicService`: forwarded to Background, which has no listener for it. The **Lock** item of the tray menu calls `auth_service::logout` directly. |
| `SHOW_POPUP` | `passbolt.tray.show-popup` | No arm in `RenderedTopicService`: forwarded to Background, which has no listener for it. |
| `HIDE_POPUP` | `passbolt.tray.hide-popup` | Rust hides the `tray-popup` window. Not forwarded, no answer. |
| `IS_READY` | `passbolt.tray.is-ready` | Sent by `index-tray.js`. Rust sets `tray_ready`, drains the tray buffer, and sends `passbolt.background.is-ready` to the tray if Background is ready. Not forwarded. |
| `OPEN_GETTING_STARTED` | `passbolt.tabs.open-website-getting-started-page` | Topic of the browser extension. Rust opens `https://www.passbolt.com/start` in the system browser and answers the origin with an empty `SUCCESS`. |
| `OPEN_TRUSTED_DOMAIN` | `passbolt.tabs.open-trusted-domain` | Topic of the browser extension. Rust shows and focuses the main window and answers the origin with an empty `SUCCESS`. |
| `ACTIVE_TAB_CLOSE` | `passbolt.active-tab.close` | Topic of the browser extension. Rust hides the `tray-popup` window and answers the origin with an empty `SUCCESS`. |

## Users

`src-tauri/src/topics/user_topics.rs`, struct `UserTopics`.

| Constant | Topic | Notes |
|---|---|---|
| `FIND_LOGGED_IN_USER` | `passbolt.users.find-logged-in-user` | Forwarded to Background. |
| `UPDATE_LOCALSTORAGE` | `passbolt.users.update-local-storage` | Forwarded to Background. |
| `GET_ALL` | `passbolt.users.get-all` | Forwarded to Background. |
| `CREATE` | `passbolt.users.create` | Forwarded to Background. |
| `UPDATE` | `passbolt.users.update` | Forwarded to Background. |
| `DELETE_DRY_RUN` | `passbolt.users.delete-dry-run` | Forwarded to Background. |
| `DELETE` | `passbolt.users.delete` | Forwarded to Background. |
| `RESEND_INVITE` | `passbolt.users.resend-invite` | Forwarded to Background. |
| `UPDATE_SECURITY_TOKEN` | `passbolt.users.update-security-token` | Forwarded to Background. |
| `UPDATE_PRIVATE_KEY` | `passbolt.user.update-private-key` | Forwarded to Background. |
| `UPDATE_AVATAR` | `passbolt.users.update-avatar` | Forwarded to Background. |

## Native topics of `config.rs`

`src-tauri/src/config.rs`. Rust handles these itself or sends them itself.

| Constant | Topic | Direction | What Rust does |
|---|---|---|---|
| `BACKGROUND_READY` | `passbolt.background.is-ready` | Background to Rust; Rust to Rendered and to the tray | Reserved. Sets `background_ready`, resolves a pending account import, delivers the cached passphrase, sends the handshake to Rendered and the ready signal to the tray. |
| `RENDERED_READY` | `passbolt.rendered.is-ready` | Rendered to Rust; Rust to Background | Sets `rendered_ready`, drains the buffer, sends the handshake. |
| `BACKGROUND_LISTENER_READY` | `passbolt.background.listener-ready` | Background to Rust | Reserved. Sends the account kit. |
| `BACKGROUND_STORE_PASSPHRASE` | `passbolt.background.store-passphrase` | Rust to Background | Reserved. Carries the passphrase cached at login to the workspace Background. |
| `BACKGROUND_AUTHENTICATION_ERROR` | `passbolt.background.authentication-error` | Background to Rust | Reserved. Rolls back an import that never signed in. |
| `BACKGROUND_SET_THEME` | `passbolt.background.set-theme` | Background to Rust to Rendered | Reserved. Writes the theme to the keyring, then relays. |
| `BACKGROUND_SET_LOCALE` | `passbolt.background.set-locale` | Background to Rust to Rendered | Reserved. Writes the locale to the keyring, then relays. |
| `BACKGROUND_SET_SECURITY_TOKEN` | `passbolt.background.set-security-token` | Background to Rust to Rendered | Reserved. Writes the security token to the keyring, then relays. |
| `BACKGROUND_ROTATE_KEY` | `passbolt.background.rotate-private-key` | Background to Rust | Reserved. Validates and stores the rotated private key, then replaces the cached one. |
| `BACKGROUND_DOWNLOAD_FILE` | `passbolt.background.download-file` | Background to Rust | Reserved. Saves a file to the downloads folder. |
| `BACKGROUND_GET_COOKIE` | `passbolt.background.get-cookie` | Background to Rust, answered | Reserved. Returns a cookie value from `CookieState`. |
| `BACKGROUND_CLIPBOARD` | `passbolt.clipboard.copy` | Background to Rust; Rendered or tray to Background | From Background: writes the system clipboard. From Rendered or the tray: forwarded. |
| `ACCOUNT_SET_CURRENT` | `passbolt.account.set-current` | Rust to Background | Reserved. Carries the account kit, with a request ID Rust registers for Rendered. |
| `SAVE_ACCOUNT` | `passbolt.background.save-account` | Background to Rust | Reserved. Writes the imported account to the keyring. |
| `BACKGROUND_HTTP_FETCH` | `passbolt.http.fetch` | Background to Rust, answered | Reserved. Proxies an HTTP call through `reqwest`. |
| `RENDERED_ASSET_FETCH` | `passbolt.rendered.asset-fetch` | Rendered or tray to Rust, answered | Returns an embedded asset of the Rendered bundle to the origin. |
| `ERROR` | `passbolt.error` | None | Reserved. In the whitelist, handled by neither topic service. |
| `BACKGROUND_IMPORT` | `passbolt.background.import` | None | Reserved. In the whitelist, handled by neither topic service. |
| `BACKGROUND_AFTER_LOGOUT` | `passbolt.auth.after-logout` | Background to Rust to Rendered | Reserved. Sets the auth mode, then relays the session expiry. |
| `RENDERED_RELOAD` | `passbolt.tab.reload` | Rendered to Rust | Reloads Rendered and Background in the current mode. |
| `BACKGROUND_CLIPBOARD_SET_TEXT` | `passbolt.background.clipboard-set-text` | Background to Rust | Reserved. Writes the system clipboard. |

## Related

- [Topic system](topic-system.md)
- [Add a topic](add-a-topic.md)
- [Background to Rendered](background-to-rendered.md)
- [Rendered and tray to Background](rendered-to-background.md)
