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
| `AccountEvents` | `passbolt.account.get` | auth, workspace |
| `RememberMeEvents` | `passbolt.remember-me.get-user-latest-choice` | auth, for the login screen of the tray popup |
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
| `authEvents.js` | `passbolt.auth.login` goes to `DesktopAuthenticateController`; `verify-server-key` to `DesktopServerKeyVerifier`. Adds the extension's `AuthCheckStatusController`, `AuthLogoutController` and `AuthIsMfaRequiredController` for the tray popup. |
| `authImportEvents.js` | Desktop only: account kit import. |
| `clipboardEvents.js` | Extension `CopyToClipboardController`, but `navigator.clipboard.writeText` is overridden to go to Rust. |
| `desktopEvents.js` | Desktop only: logout, passphrase hand-over, `passbolt.auth-import.sign-in`, `passbolt.rendered.is-ready`. |
| `exportResourcesEvents.js` | `export-to-file` goes to `ExportResourcesFileDesktopController`. |
| `favoriteEvents.js`, `metadataEvents.js`, `passwordExpiryEvents.js`, `rbacEvents.js`, `secretHistoryEvents.js`, `tagEvents.js`, `userPassphrasePolicies.js` | Extension controllers, a selection of topics. |
| `keyringEvents.js` | The two key downloads go to desktop controllers; `passbolt.keyring.get-private-key` is inline. |
| `localeEvents.js`, `themeEvents.js` | Inline handlers that also emit `passbolt.background.set-locale` or `passbolt.background.set-theme`, so Rust stores the choice in the account metadata of the OS keyring (`settings_service::apply_vault_write`). |
| `userEvents.js` | Inline handlers on `UserModel` and `AccountModel`; `passbolt.users.update-security-token` also emits `passbolt.background.set-security-token`; `passbolt.user.update-private-key` goes to `UpdatePrivateKeyController`. |

## Replaced controllers

The browser extension relies on things a desktop app does not have: a browser tab, `browser.downloads`, the `chrome.runtime` port. These controllers replace the extension's behaviour.

| Desktop controller | Replaces | Why |
|---|---|---|
| `DesktopAuthenticateController` with `LoginUserService` | The extension's login controller | No "remember me" and no SSO. Emits `passbolt.auth.after-login` or `passbolt.auth.redirect-to-mfa` with the passphrase, so Rust can carry it to the workspace and drive the MFA page. |
| `AuthVerifyServerKeyDesktopController` with `DesktopServerKeyVerifier` | `AuthVerifyServerKeyController` | No tab to hand over to the server page on an unknown key: throws `AccountNotFoundError`. Retries once after a logout when a session is still open. |
| `AuthLogoutController` | The extension's logout controller | Uses `AuthLogoutService` from `passbolt-styleguide`, then emits `passbolt.auth.logout` so Rust navigates Rendered and Background to auth mode. Bound by `desktopEvents.js`; `authEvents.js` binds the extension's own controller to the same topic. |
| `DesktopSetAccountController` | none | The account comes from the OS keyring through Rust, as an account kit, at each start, instead of persisting in the extension's storage. |
| `DesktopPassphraseStorageController` | none | Receives the passphrase Rust carried across the navigation. |
| `DesktopRenderedIsReadyController` | none | Refreshes the CSRF token with `User.retrieveAndStoreCsrfToken()` when Rendered is ready. |
| `DownloadUserPrivateKeyController`, `DownloadUserPublicKeyController` | The extension's key download controllers | Build a `data:` URL with `FileService.blobToDataURL` and emit `passbolt.background.download-file` with `{content, filename}`. Rust decodes it and writes the file to the user's download folder (`download_service::download`). Filenames: `passbolt_private.asc`, `passbolt_public.asc`. |
| `ExportResourcesFileDesktopController` with `ExportResourcesFileService` | The extension's export controller | Same download path. The file is `passbolt-export-YYYY-MM-DD.kdbx` or `.csv`, with MIME `application/x-keepass` or `text/csv`. Uses the passphrase from `PassphraseStorageService`. |
| `UpdatePrivateKeyController` | The extension's passphrase change | After `AccountModel.rotatePrivateKeyPassphrase` and `updatePrivateKey`, flushes and re-stores the passphrase, emits `passbolt.background.rotate-private-key` so Rust updates the keyring, and downloads `passbolt-recovery-kit.asc`. |
| `ImportAccountController`, `VerifyAccountKitController`, `VerifyPassphraseController` | none | The desktop account kit import. |

## What the extension sees of its environment

| Extension expectation | Desktop answer |
|---|---|
| `worker.port` with `on`, `emit`, `request` | `IPCHandler` |
| `chrome.storage.local`, `chrome.storage.session` | Polyfills, see [Background polyfills](background-polyfills.md) |
| `chrome.alarms` for session checks and keep-alive | Timer polyfill, plus `GlobalAlarmService` |
| `chrome.cookies.get` for the CSRF token | IPC to Rust's cookie jar |
| `fetch` to the API | IPC to Rust's `reqwest` client |
| `navigator.clipboard` | Overridden to emit `passbolt.background.clipboard-set-text` |
| `chrome.runtime.getManifest().version` | `2.1.0`, the version of `apps/background-webview/package.json` |
| i18n through `passbolt-browser-extension/src/all/background_page/sdk/i18n` | The extension's i18next setup; locale files are copied by webpack, see [Bundling and embedding](bundling.md) |

## Styleguide code in Background

Background also imports a few modules of `passbolt-styleguide`:

- `src/shared/services/api/auth/AuthLogoutService` in `AuthLogoutController`.
- `src/shared/models/entity/abstract/entity` and `entitySchema` in `AuthImportEntity`.

## Related

- [Background webview](background-webview.md): when each module is registered.
- [Background polyfills](background-polyfills.md): the APIs the extension code calls.
- [IPC](../ipc/README.md): what Rust does with `download-file`, `rotate-private-key` and the other native topics.
