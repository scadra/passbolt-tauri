---
title: Browser extension reuse
sidebar_position: 7
---

# Browser extension reuse

This page lists which parts of `passbolt-browser-extension` run in the Background webview, which ones the desktop app replaces, and why.

## How the extension is consumed

The Background app depends on `passbolt-browser-extension` pinned at `5.11.1`, and imports its source files directly from `node_modules`:

```js
import {ResourceEvents} from 'passbolt-browser-extension/src/all/background_page/event/resourceEvents';
import Keyring from "passbolt-browser-extension/src/all/background_page/model/keyring";
```

There is no build of the extension and no manifest. Webpack bundles the imported modules and everything they import, including `openpgp` (`^6.1.1`), which the desktop code never imports itself: all OpenPGP work goes through the extension's services, such as `OpenpgpAssertion`, `CheckPassphraseService`, `VerifyMessageService`, `Keyring` and the decrypt and encrypt services behind the resource and secret controllers.

The extension ships `AppEvents` (`src/all/background_page/event/appEvents.js`), a large module that binds the topics of its main app. The desktop app does not load it. Each `main-*.js` registers only the event modules the mode needs. The comment in `accountRecoveryEvents.js` states the intent: avoid loading `AppEvents` and the events the desktop app does not need.

## Extension event modules used as they are

These modules come from `passbolt-browser-extension/src/all/background_page/event/` and are registered unchanged.

| Module | Main topics | Modes |
|---|---|---|
| `PownedPasswordEvents` | `passbolt.secrets.powned-password` | import, workspace |
| `ConfigEvents` | `passbolt.config.read`, `passbolt.config.readAll`, `passbolt.addon.is-configured`, `passbolt.addon.check-domain`, `passbolt.addon.get-domain`, `passbolt.addon.get-version`, `passbolt.addon.get-url` | auth, workspace |
| `OrganizationSettingsEvents` | `passbolt.organization-settings.get` | auth, workspace |
| `AccountEvents` | `passbolt.account.get` | workspace |
| `ActionLogEvents` | `passbolt.actionlogs.find-all-for` | workspace |
| `CommentEvents` | `passbolt.comments.find-all-by-resource`, `create`, `delete` | workspace |
| `FolderEvents` | 6 folder topics | workspace |
| `GroupEvents` | 6 group topics | workspace |
| `ImportResourcesEvents` | `passbolt.import-resources.import-file` | workspace |
| `MfaEvents` | `passbolt.mfa-policy.*`, `passbolt.mfa-setup.*` | workspace |
| `MultiFactorAuthenticationEvents` | `passbolt.mfa.disable-for-user` | workspace |
| `PasswordPoliciesEvents` | `passbolt.password-policies.get`, `save`, `get-admin-settings` | workspace |
| `PermissionEvents` | `passbolt.permissions.find-aco-permissions-for-display` | workspace |
| `ResourceEvents` | 13 resource topics | workspace |
| `ResourceTypeEvents` | `passbolt.resource-type.get-or-find-all`, `find-all-by-deleted-and-non-deleted`, `passbolt.resource-types.update-all-deleted-status` | workspace |
| `RoleEvents` | `passbolt.role.get-all`, `passbolt.role.update-local-storage` | workspace |
| `SecretEvents` | `passbolt.secret.find-by-resource-id` | workspace |
| `ShareEvents` | `passbolt.share.get-folders`, `resources.save`, `folders.save`, `search-aros` | workspace |

## Desktop event modules

The 17 modules in `apps/background-webview/src/events/` rebuild a subset of the extension's event files. Most of them bind the same topics to the same extension controllers, but pick only the topics the desktop app needs, so that no unused controller (with its browser dependencies) is loaded. A few bind desktop controllers instead.

| Desktop module | What differs from the extension |
|---|---|
| `accountRecoveryEvents.js` | Only the 6 account recovery topics of the workspace; extension controllers. |
| `authEvents.js` | `passbolt.auth.login` goes to `DesktopAuthenticateController`; `verify-server-key` to `AuthVerifyServerKeyDesktopController`. |
| `authImportEvents.js` | Desktop only: account kit import. |
| `clipboardEvents.js` | Extension `CopyToClipboardController`, but `navigator.clipboard.writeText` is overridden to go to Rust. |
| `desktopEvents.js` | Desktop only: logout, passphrase hand-over, `passbolt.auth-import.sign-in`, `passbolt.rendered.is-ready`. |
| `exportResourcesEvents.js` | `export-to-file` goes to `ExportResourcesFileDesktopController`. |
| `favoriteEvents.js`, `metadataEvents.js`, `passwordExpiryEvents.js`, `rbacEvents.js`, `secretHistoryEvents.js`, `tagEvents.js`, `userPassphrasePolicies.js` | Extension controllers, a selection of topics. |
| `keyringEvents.js` | The two key downloads go to desktop controllers; `passbolt.keyring.get-private-key` is inline. |
| `localeEvents.js`, `themeEvents.js` | Inline handlers that also emit `passbolt.background.set-locale` or `passbolt.background.set-theme`, so Rust stores the choice in the account metadata of the OS keyring (`settings_service::apply_vault_write`). |
| `userEvents.js` | Inline handlers on `UserModel` and `AccountModel`; `passbolt.users.update-security-token` also emits `passbolt.background.set-security-token`; `passbolt.user.update-private-key` goes to `UpdatePrivateKeyController`. |
