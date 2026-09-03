---
title: Topic system
sidebar_position: 9
---

# Topic system

This page explains how topics are declared in Rust with `define_topics!`, how they become the whitelist, where the native topics live, and where the JS side writes them.

## What a topic is

A topic is a string, by convention `passbolt.<area>.<verb>`, for example `passbolt.resources.find-details`. It names what a message is about. The JS code of the extension and of the styleguide already uses these strings; the Rust side declares them only to know which ones to let through, and to match the ones it handles itself.

## The `define_topics!` macro

It is declared at the top of `src-tauri/src/lib.rs`, before `pub mod topics;`, with `#[macro_export]`:

```rust title="src-tauri/src/lib.rs"
#[macro_export]
macro_rules! define_topics {
    ($name:ident { $($const_name:ident => $value:expr),* $(,)? }) => {
        pub struct $name;

        impl $name {
            $(pub const $const_name: &'static str = $value;)*

            pub fn values() -> Vec<&'static str> {
                vec![$($value),*]
            }
        }
    };
}
```

For one invocation it generates:

- an empty `pub struct` with the given name;
- one `pub const NAME: &'static str` per entry;
- `values()`, which returns every string of the struct, in declaration order.

### Example

`src-tauri/src/topics/favorite_topics.rs`:

```rust title="src-tauri/src/topics/favorite_topics.rs"
define_topics!(FavoriteTopics {
    ADD => "passbolt.favorite.add",
    DELETE => "passbolt.favorite.delete",
});
```

expands to:

```rust
pub struct FavoriteTopics;

impl FavoriteTopics {
    pub const ADD: &'static str = "passbolt.favorite.add";
    pub const DELETE: &'static str = "passbolt.favorite.delete";

    pub fn values() -> Vec<&'static str> {
        vec!["passbolt.favorite.add", "passbolt.favorite.delete"]
    }
}
```

The topic services compare against the constants in `match` guards:

```rust
t if t == AuthenticationTopics::AFTER_LOGIN => bg::handle_after_login(app, state, &ipc),
```

## The 37 topic modules

`src-tauri/src/topics/mod.rs` declares one module per area. Each file holds one `define_topics!` call.

| Module | Struct | Topics |
|---|---|---|
| `account_recovery_topics` | `AccountRecoveryTopics` | 6 |
| `account_topics` | `AccountTopics` | 1 |
| `action_logs_topics` | `ActionLogsTopics` | 1 |
| `auth_import_topics` | `AuthImportTopics` | 5 |
| `authentication_topics` | `AuthenticationTopics` | 13 |
| `clipboard_topics` | `ClipboardTopics` | 3 |
| `comment_topics` | `CommentTopics` | 3 |
| `favorite_topics` | `FavoriteTopics` | 2 |
| `folder_topics` | `FolderTopics` | 8 |
| `group_topics` | `GroupTopics` | 7 |
| `import_export_topics` | `ImportExportTopics` | 3 |
| `keyring_topics` | `KeyringTopics` | 6 |
| `locale_storage_topics` | `LocalStorageTopics` | 6 |
| `locale_topics` | `LocaleTopics` | 2 |
| `metadata_topics` | `MetadataTopics` | 4 |
| `mfa_topics` | `MfaTopics` | 10 |
| `password_expiry_topics` | `PasswordExpiryTopics` | 2 |
| `password_generator_topics` | `PasswordGeneratorTopics` | 1 |
| `password_policies_topics` | `PasswordPoliciesTopics` | 5 |
| `permission_topics` | `PermissionTopics` | 1 |
| `powned_password_topics` | `PownedPasswordTopics` | 1 |
| `progress_topics` | `ProgressTopics` | 4 |
| `quickaccess_topics` | `QuickAccessTopics` | 2 |
| `rbac_topics` | `RbacTopics` | 1 |
| `remember_me_topics` | `RememberMeTopics` | 1 |
| `resource_topics` | `ResourceTopics` | 11 |
| `resource_type_topics` | `ResourceTypeTopics` | 1 |
| `role_topics` | `RoleTopics` | 2 |
| `secret_history_topics` | `SecretHistoryTopics` | 4 |
| `secret_topics` | `SecretTopics` | 2 |
| `settings_topics` | `SettingTopics` | 4 |
| `share_topics` | `ShareTopics` | 4 |
| `sso_topics` | `SsoTopics` | 1 |
| `tag_topics` | `TagTopics` | 5 |
| `theme_topics` | `ThemeTopics` | 2 |
| `tray_topics` | `TrayTopics` | 8 |
| `user_topics` | `UserTopics` | 11 |

That is 153 entries, 152 distinct strings: `passbolt.password-generator.settings` is declared in both `PasswordGeneratorTopics::GET_SETTINGS` and `SettingTopics::PASSWORD_GENERATOR_SETTINGS`. Every string is listed in the [Topic catalog](topic-catalog.md).

Four modules serve the tray popup and the quick access app it runs: `TrayTopics` (the tray window, and three topics of the browser extension that open a tab or close the popup), `QuickAccessTopics`, `SsoTopics` and `RememberMeTopics`.

## The native constants of `config.rs`

The topics that Rust handles itself, or sends itself, are plain constants in `src-tauri/src/config.rs`, not `define_topics!` entries:

| Constant | Topic |
|---|---|
| `BACKGROUND_READY` | `passbolt.background.is-ready` |
| `RENDERED_READY` | `passbolt.rendered.is-ready` |
| `BACKGROUND_LISTENER_READY` | `passbolt.background.listener-ready` |
| `BACKGROUND_STORE_PASSPHRASE` | `passbolt.background.store-passphrase` |
| `BACKGROUND_AUTHENTICATION_ERROR` | `passbolt.background.authentication-error` |
| `BACKGROUND_SET_THEME` | `passbolt.background.set-theme` |
| `BACKGROUND_SET_LOCALE` | `passbolt.background.set-locale` |
| `BACKGROUND_SET_SECURITY_TOKEN` | `passbolt.background.set-security-token` |
| `BACKGROUND_ROTATE_KEY` | `passbolt.background.rotate-private-key` |
| `BACKGROUND_DOWNLOAD_FILE` | `passbolt.background.download-file` |
| `BACKGROUND_GET_COOKIE` | `passbolt.background.get-cookie` |
| `BACKGROUND_CLIPBOARD` | `passbolt.clipboard.copy` |
| `ACCOUNT_SET_CURRENT` | `passbolt.account.set-current` |
| `SAVE_ACCOUNT` | `passbolt.background.save-account` |
| `BACKGROUND_HTTP_FETCH` | `passbolt.http.fetch` |
| `RENDERED_ASSET_FETCH` | `passbolt.rendered.asset-fetch` |
| `ERROR` | `passbolt.error` |
| `BACKGROUND_IMPORT` | `passbolt.background.import` |
| `BACKGROUND_AFTER_LOGOUT` | `passbolt.auth.after-logout` |
| `RENDERED_RELOAD` | `passbolt.tab.reload` |
| `BACKGROUND_CLIPBOARD_SET_TEXT` | `passbolt.background.clipboard-set-text` |

Two of them duplicate a module entry: `passbolt.background.save-account` (`AuthImportTopics::SAVE_ACCOUNT`) and `passbolt.clipboard.copy` (`ClipboardTopics::CLIPBOARD_COPY_EVENT`).

`config.rs` also holds the six channel names (`RENDERED_IPC_MESSAGE`, `RENDERED_IPC_FORWARD`, `TRAY_IPC_MESSAGE`, `TRAY_IPC_FORWARD`, `BACKGROUND_IPC_MESSAGE`, `BACKGROUND_IPC_FORWARD`); they are event names, not topics.

## `AllowedTopics`: from declarations to the whitelist

`src-tauri/src/models/messaging.rs`. `AllowedTopics::default()`:

1. Calls `values()` on each of the 37 structs, listed in `all_topic_sets`, and inserts every string into `topics`, a `HashSet<String>`.
2. Inserts the 21 native constants of `config.rs` (the `native` list).
3. Builds `reserved_topics` from the 22 topics of the `reserved` list: 17 native constants, `AuthenticationTopics::AFTER_LOGIN`, `AuthenticationTopics::REQUIRE_MFA` and the three `LocalStorageTopics::BACKGROUND_LOCALSTORAGE_*`.

The result holds 171 distinct topics: 152 from the modules, plus 19 native constants that no module declares.

| Method | Returns `true` when |
|---|---|
| `is_allowed(topic)` | `topic` is in `topics`. |
| `is_allowed_from_rendered(topic)` | `topic` is in `topics` and not in `reserved_topics`. |

`RenderedTopicService` owns one `AllowedTopics`, built once when its listener is registered: the Rendered listener and the tray listener each have their own, with the same content, and both call `is_allowed_from_rendered`. So the reserved topics are refused from the tray exactly as from Rendered. `BackgroundTopicService` does not use `AllowedTopics`: it matches its topics directly and accepts UUID topics as responses. See [Rendered and tray to Background](rendered-to-background.md) and [Background to Rendered](background-to-rendered.md).

:::note
A struct must be listed by hand in `all_topic_sets` in `AllowedTopics::default()`. Adding a module to `topics/mod.rs` alone does not put its topics in the whitelist.
:::

## Topics on the JS side

The JS side does not import the Rust constants. The rule `.claude/rules/no-magic-ipc-topics.md` asks for every topic to be written once, in a topic file, and imported from there. The strings are written in:

| Where | Topics |
|---|---|
| `passbolt-browser-extension` and `passbolt-styleguide` | The business topics, and those `ExtQuickAccess` sends from the tray. |
| `apps/background-webview/src/enumerations/appEventEnumeration.js` | The desktop topics of Background: 17 constants, such as `USER_LOGGED_IN` (`passbolt.auth.after-login`), `BACKGROUND_READY`, `SAVE_ACCOUNT`, `ROTATE_KEY`, `CLIPBOARD_SET_TEXT` and the three `LOCALSTORAGE_*`. |
| `apps/rendered-webview/src/topics/trayTopics.js` | A JS mirror of `tray_topics.rs` for four topics: `TRAY_SHOW_MAIN_WINDOW`, `TRAY_LOCK_SESSION`, `TRAY_SHOW_POPUP`, `TRAY_HIDE_POPUP`. Its header asks to keep it in sync with the Rust file. No file imports it yet. |
| `apps/*/src/shared/IPCHandler.js` | `passbolt.background.listener-ready` and the `passbolt.rendered.localstorage-*` topics, as literals. |
| `apps/background-webview/src/main-auth.js`, `main-workspace.js`, `src/events/*` | Literals for `passbolt.account.set-current`, the SSO and quick access stubs, and the topics each event group listens to. |
| `apps/rendered-webview/index-tray.js`, `src/App*.js`, `src/components/RenderedWebview.js` | Literals for `passbolt.tray.is-ready`, `passbolt.background.is-ready`, `passbolt.rendered.is-ready` and the requests of the auth screen. |

A typo on either side makes a topic unknown, and Rust drops it.

## Related

- [Topic catalog](topic-catalog.md)
- [Add a topic](add-a-topic.md)
- [Rendered and tray to Background](rendered-to-background.md)
