---
title: Background webview
sidebar_position: 3
---

# Background webview

This page describes the hidden webview: its three entry points, the order in which it installs its polyfills, and how each mode boots and signs the user in.

## Layout of `apps/background-webview`

| Path | Content |
|---|---|
| `index-import.js`, `index-auth.js`, `index-workspace.js` | Entry points, one per mode. |
| `src/main-import.js`, `src/main-auth.js`, `src/main-workspace.js` | `MainImport`, `MainAuth`, `MainWorkspace`: register the topic listeners of the mode. |
| `src/polyfill/` | The `chrome.*` and `window.fetch` shims. See [Background polyfills](background-polyfills.md). |
| `src/shared/IPCHandler.js` | The port: emit, listen and request over Tauri events. See [JavaScript IPC client](ipc-client.md). |
| `src/shared/Logger.js` | `debug`, `info`, `warn`, `error` with a `[Background]` prefix, silent when `NODE_ENV` is `production`. Used once, by `IPCHandler.emit`. |
| `src/events/` | 17 desktop event modules that bind topics to controllers. |
| `src/controllers/` | 13 desktop controllers that replace or wrap extension controllers. |
| `src/services/` | Desktop services: login, account kit check, account kit storage, export, `_passbolt_data` initialisation, alarms. |
| `src/entity/AuthImportEntity/` | `AuthImportEntity`, the validated account kit plus its passphrase. |
| `src/enumerations/appEventEnumeration.js` | The topic constants the desktop code emits. |
| `src/models/`, `src/data/` | `CurrentUser`, `PassboltData`, `Settings` models (unused by the runtime code), and account fixtures for tests. |
| `test/` | Jest setup. See [Testing](testing.md). |

## Entry points

The three `index-*.js` files are identical except for the main class they import. Each one imports the polyfills in a fixed order, then runs `new Main()`.

```js title="apps/background-webview/index-workspace.js"
import './src/polyfill/browserPolyfill';
import './src/polyfill/browserSecurityPolyfill';
import "./src/polyfill/commandPolyfill"
import './src/polyfill/desktopPolyfill';
import './src/polyfill/storagePolyfill';
import './src/polyfill/runtimePolyfill';
import './src/polyfill/alarmPolyfill';
import './src/polyfill/cookiePolyfill';
import './src/polyfill/scriptingPolyfill';
import './src/polyfill/sessionStoragePolyfill';
import './src/polyfill/fetchPolyfill';
import Main from "./src/main-workspace";

new Main();
```

The order matters:

- `browserPolyfill` creates `window.chrome` and aliases `global.browser` to it, so every later polyfill and the extension code see the same object.
- `storagePolyfill` creates `window.chrome.storage`, which `sessionStoragePolyfill` then extends with `storage.session`.
- `cookiePolyfill` and `fetchPolyfill` call `IPCHandler.getInstance()`, which creates the singleton port and starts listening on `background-ipc-forward` before the main class runs.

ES module imports are hoisted and run in order, so all polyfills are in place before the extension modules imported by `main-*.js` evaluate.

## The worker and its port

The extension code expects a `worker` object with a `port` that has `on`, `once`, `emit` and `request`, as in the browser extension. Each main class builds it the same way:

```js
this.worker = {port: IPCHandler.getInstance()};
```

Every event module then registers listeners with `worker.port.on(topic, handler)`. A handler receives the `requestId` first, then the arguments, and answers with `worker.port.emit(requestId, 'SUCCESS', result)` or `worker.port.emit(requestId, 'ERROR', error)`.

## Import mode

`MainImport` checks an account kit file and hands it to Rust.

```js title="apps/background-webview/src/main-import.js"
async listen() {
  await localStorage.clear();
  AuthImportEvents.listen(this.worker);
  PownedPasswordEvents.listen(this.worker);
}
```

| Topic | Controller | What it does |
|---|---|---|
| `passbolt.background.verify-account-kit` | `VerifyAccountKitController` | Runs `VerifyAccountKitService.verify`, checks the domain is `https:`, stores an `AuthImportEntity` in `AuthImportStorageService`, answers with the account kit. |
| `passbolt.auth-import.verify-passphrase` | `VerifyPassphraseController` | Checks the passphrase against the imported private key, then stores it in the `AuthImportEntity`. |
| `passbolt.auth-import.import-account` | `ImportAccountController` | Sends the account kit to Rust with `passbolt.background.save-account`. |
| `passbolt.secrets.powned-password` | extension `PownedPasswordEvents` | Checks a passphrase against the pwned passwords range API. |

`VerifyAccountKitService.verify` takes the base64 string of the uploaded file and:

1. Rejects an empty value, a non-string, or a string `validator.isBase64` refuses.
2. Decodes it with `Buffer.from(..., "base64")` into an OpenPGP clear-signed message, read with `OpenpgpAssertion.readClearMessageOrFail`.
3. Parses the signed text as JSON and validates it with `new AuthImportEntity({account_kit})`, which applies the extension's `AccountEntity` schema.
4. Verifies the signature with the kit's own `user_public_armored_key` through the extension's `VerifyMessageService.verifyClearMessage`.

`AuthImportStorageService` is a static in-memory holder (`set`, `get`, `flush`, `findPrivate`). Its `findPrivate()` returns `{armoredKey}` from the kit, which lets `VerifyPassphraseController` pass the service itself to the extension's `CheckPassphraseService` as if it were a keyring.

`ImportAccountController` sends the kit with the pending request ID attached:

```js
const accountKit = authImportAccount.account_kit.toDto(AccountEntity.ALL_CONTAIN_OPTIONS);
await this.worker.port.request(SAVE_ACCOUNT, {...accountKit, requestId: this.requestId});
```

Rust writes the account to the OS keyring, switches to auth mode and navigates Rendered and Background. It keeps the Rendered `requestId` and answers it with `SUCCESS` once the new Background announces `passbolt.background.is-ready`.

## Auth mode

`MainAuth` does nothing until Rust sends the account. It registers one listener in its constructor:

```js title="apps/background-webview/src/main-auth.js"
this.worker.port.on('passbolt.account.set-current', async(requestId, account) => {
  // keep only the keys starting with "resourceGridUserSetting-"
  ...
  localStorage.clear();
  ...
  const controller = new DesktopSetAccountController(this.worker, requestId, account);
  await controller._exec();
  await this.listen();
});
```

The handler:

1. Clears the webview's `localStorage`, keeping the `resourceGridUserSetting-*` keys (the column settings of the resource grid).
2. Runs `DesktopSetAccountController`, which turns the account kit into the extension's local data and emits `passbolt.background.is-ready`.
3. Calls `listen()`, which reads the account back with `GetLegacyAccountService.get()`, builds `apiClientOptions` with `BuildApiClientOptionsService.buildFromAccount`, and registers `AuthEvents`, `AccountEvents`, `RememberMeEvents`, `ConfigEvents`, `LocaleEvents`, `DesktopEvents` and `OrganizationSettingsEvents`, plus two stubs for the tray popup (see [Stubs for the tray popup](#stubs-for-the-tray-popup)).

`DesktopSetAccountController.exec()` sets the account up, then announces that Background is ready:

```js title="apps/background-webview/src/controllers/desktopSetAccountController.js"
const accountDto = new AccountEntity({...this.accountKit.accountMetaData, ...this.accountKit.accountSecret});
await this.initPassboltDataLocalStorageService.initPassboltData(accountDto);
await Config.init();
if (this.accountKit.accountMetaData?.theme) {
  Config.write('user.settings.theme', this.accountKit.accountMetaData.theme);
}
if (this.accountKit.accountMetaData?.locale) {
  Config.write('user.settings.locale', this.accountKit.accountMetaData.locale);
}
//Call the main process
this.worker.port.emit(BACKGROUND_READY);
```

`InitPassboltDataLocalStorageService.initPassboltData` writes an empty `_passbolt_data` object with `chrome.storage.local.set`, adds the account with the extension's `AccountModel.add`, then reloads the extension's `LocalStorage`. Both writes go through the storage polyfill, which keeps `_passbolt_data` in `sessionStorage` too (that is how the workspace finds it) and the [storage sync](storage-sync.md) copies it to Rendered and the tray popup.

### Sign in

The Rendered login form, or the login page of the tray popup, sends `passbolt.auth.login` with the passphrase. `DesktopAuthenticateController.exec` runs:

1. `Config.init()`.
2. `LoginUserService.checkPassphrase`: decrypts the private key with the extension's `CheckPassphraseService` over a `Keyring`.
3. `OrganizationSettingsModel.getOrFind(true)`: a fresh request that also gets the CSRF cookie set.
4. `LoginUserService.login`: the GPGAuth challenge with `AuthVerifyLoginChallengeService.verifyAndValidateLoginChallenge(userKeyFingerprint, userPrivateArmoredKey, passphrase)`, then `PassphraseStorageService.set(passphrase, -1)`. A `UserAlreadyLoggedInError` is ignored.
5. `LoginUserService.isMfaRequired`: calls `AuthenticationStatusService.isAuthenticated()` and returns `error.details.mfa_providers[0]` on a `MfaAuthenticationRequiredError`.
6. Emits `passbolt.auth.redirect-to-mfa` with `{provider, passphrase}`, or `passbolt.auth.after-login` with the passphrase.

On any error it answers `ERROR` and also emits `passbolt.background.authentication-error`. Rust uses that signal to roll back an import that never signed in.

```mermaid
sequenceDiagram
  participant RV as Rendered AppAuthentication
  participant Rust
  participant BG as Background MainAuth
  BG->>Rust: passbolt.background.listener-ready
  Rust->>BG: passbolt.account.set-current with accountMetaData and accountSecret
  BG->>BG: DesktopSetAccountController.exec
  BG->>Rust: passbolt.background.localstorage-update for _passbolt_data
  BG->>Rust: passbolt.background.is-ready
  RV->>Rust: passbolt.rendered.is-ready
  Rust->>RV: passbolt.background.is-ready
  RV->>Rust: passbolt.auth.login with passphrase
  Rust->>BG: passbolt.auth.login
  BG->>Rust: passbolt.http.fetch, GPGAuth challenge
  BG->>Rust: passbolt.auth.after-login with passphrase
  Rust->>Rust: cache passphrase, navigate Background to workspace
```

### Server key checks and the other auth topics

`AuthEvents` (`src/events/authEvents.js`) binds:

| Topic | Controller |
|---|---|
| `passbolt.auth.login` | `DesktopAuthenticateController` |
| `passbolt.auth.verify-server-key` | `DesktopServerKeyVerifier` |
| `passbolt.auth.get-server-key` | extension `GetServerKeyController` |
| `passbolt.auth.replace-server-key` | extension `ReplaceServerKeyController` |
| `passbolt.auth.verify-passphrase` | extension `CheckPassphraseController` |
| `passbolt.auth.post-login-redirect` | answers `SUCCESS` and does nothing else |
| `passbolt.auth.check-status` | extension `AuthCheckStatusController`, for the tray popup |
| `passbolt.auth.logout` | extension `AuthLogoutController`, for the tray popup |
| `passbolt.auth.is-mfa-required` | extension `AuthIsMfaRequiredController`, for the tray popup |

`DesktopServerKeyVerifier` (in `src/controllers/authVerifyServerKeyDesktopController.js`) subclasses the extension's `AuthVerifyServerKeyController`. When the server answers that there is "no user associated" with the key, the extension would hand the tab over to the server page. The desktop app has no tab, so `onVerifyError` throws an `AccountNotFoundError` with a message that asks the user to import the account again.

The same file still exports `AuthVerifyServerKeyDesktopController`, a wrapper that logs out and retries once when the verify fails with "x-gpgauth-authenticated should be set to false during the verify stage". No event module uses it any more: `authEvents.js` binds `DesktopServerKeyVerifier` directly.

:::note
`passbolt.auth.logout` is bound twice in auth and workspace mode: by `authEvents.js` (extension `AuthLogoutController`, which takes a `withRedirection` argument) and by `desktopEvents.js` (the desktop `AuthLogoutController`). Both run on each logout request. In workspace mode `AuthEvents.listen(this.worker)` gets no `apiClientOptions` and no account.
:::

### Stubs for the tray popup

The tray popup runs the extension's quick access app, which asks for things the desktop does not have. `MainAuth` answers them with fixed values:

| Topic | Answer | Why |
|---|---|---|
| `passbolt.sso.get-local-configured-provider` | `SUCCESS`, `null` | SSO is not supported on the desktop; `null` makes the popup hide its SSO section. |
| `passbolt.quickaccess.prepare-resource` | `SUCCESS`, `{name: "", uris: [""], username: "", secret_clear: ""}` | The extension pre-fills a new resource from the active browser tab; there is none. |

`MainWorkspace` registers the same `prepare-resource` stub. See [Tray popup webview](tray-webview.md#what-background-answers).

## Workspace mode

`MainWorkspace` boots the full extension. Its constructor starts listening for the account kit before it awaits anything, because Rust sends it once, as soon as the listener is ready:

```js title="apps/background-webview/src/main-workspace.js"
constructor() {
  this.worker = {port: IPCHandler.getInstance()};
  this.accountKit = waitForAccountKit(this.worker.port);
  this.initWorkspace();
}

async initWorkspace() {
  await this.initStorage();                       // LocalStorage.init(), Config.init()
  await ensureWorkspaceAccount(this.worker, this.accountKit);
  await publishAccountData();
  await this.listenToEvents();                    // ends with emit(BACKGROUND_READY)
  StartLoopAuthSessionCheckService.exec();
  KeepSessionAliveService.start();
  browser.alarms.onAlarm.removeListener(GlobalAlarmService.exec);
  browser.alarms.onAlarm.addListener(GlobalAlarmService.exec);
  navigator.clipboard.writeText = async data => {
    await this.worker.port.emit(CLIPBOARD_SET_TEXT, data);
  };
}
```

The account normally survives the navigation from auth mode: the storage polyfill keeps `_passbolt_data` in `sessionStorage`. `src/services/workspaceAccountService.js` covers the case where it does not:

| Function | Behaviour |
|---|---|
| `waitForAccountKit(port)` | Returns a promise resolved by the first `passbolt.account.set-current` message, with `{requestId, accountKit}`. |
| `hasTrustedDomain()` | `true` when `Config.read("user.settings.trustedDomain")` is defined. |
| `ensureWorkspaceAccount(worker, accountKitPromise, timeout)` | Returns at once if the configuration knows the domain. Otherwise it waits for the account kit, at most `ACCOUNT_KIT_TIMEOUT` (10000 ms), runs `DesktopSetAccountController.initAccount()` and answers the kit's `requestId` with `SUCCESS`. It throws "The account of the workspace is missing and was not received." on timeout. |
| `publishAccountData(storage)` | Reads `_passbolt_data` from `browser.storage.local` and writes it back, so the storage sync sends it to Rendered again. Rust holds it until Rendered is ready. |

`listenToEvents()` reads `apiClientOptions` from `User.getInstance().getApiClientOptions()` and the account with `GetLegacyAccountService.get({role: true})`, registers 34 event modules (listed in [Browser extension reuse](extension-reuse.md)), then emits `passbolt.background.is-ready`.

After the listeners, three loops start:

- `StartLoopAuthSessionCheckService.exec()` from the extension schedules the `AuthSessionCheck` alarm.
- `KeepSessionAliveService.start()` from the extension schedules its keep-alive alarm.
- `GlobalAlarmService.exec` dispatches each alarm by name: `AuthSessionCheck` to `AuthSessionCheckService.handleAuthStatusCheckAlarm`, and `KeepSessionAliveService.ALARM_NAME` to `KeepSessionAliveService.handleKeepSessionAlive`.

`AuthSessionCheckService.handleAuthStatusCheckAlarm` calls `CheckAuthStatusService.checkAuthStatus(true)` and emits `passbolt.auth.after-logout` when the session is gone. Rust then switches the mode to auth and forwards the event to Rendered, which shows the session expired dialog.

The override of `navigator.clipboard.writeText` routes clipboard writes from the extension's `CopyToClipboardController` to Rust, with the topic `passbolt.background.clipboard-set-text`. The extension's `ClipboardProviderService` returns `navigator.clipboard` in this environment, because the runtime polyfill reports no `manifest_version`.

### Passphrase hand-over

The passphrase cached by Rust at sign in reaches the workspace Background after it is ready:

```mermaid
sequenceDiagram
  participant BG as Background MainWorkspace
  participant Rust
  participant RV as Rendered AppWorkspace
  BG->>Rust: passbolt.background.listener-ready
  Rust->>BG: passbolt.account.set-current
  BG->>BG: initStorage, ensureWorkspaceAccount, publishAccountData
  BG->>Rust: passbolt.background.localstorage-update, buffered
  BG->>Rust: passbolt.background.is-ready
  Rust->>BG: passbolt.background.store-passphrase
  BG->>BG: PassphraseStorageService.set passphrase, -1
  Rust->>RV: navigate to index-workspace.html
  RV->>Rust: passbolt.rendered.is-ready
  Rust->>RV: buffered localstorage updates, then passbolt.background.is-ready
```

`DesktopPassphraseStorageController` stores it with `PassphraseStorageService.set(passphrase, -1)`: `-1` keeps it for the whole session, so the user is not prompted again for each decryption.

## Desktop event modules

| Module | Topics | Mode |
|---|---|---|
| `authImportEvents.js` | `passbolt.background.verify-account-kit`, `passbolt.auth-import.verify-passphrase`, `passbolt.auth-import.import-account` | import |
| `authEvents.js` | `passbolt.auth.login`, `verify-server-key`, `get-server-key`, `replace-server-key`, `verify-passphrase`, `post-login-redirect` | auth, workspace |
| `desktopEvents.js` | `passbolt.auth.logout`, `passbolt.background.store-passphrase`, `passbolt.auth-import.sign-in`, `passbolt.rendered.is-ready` | auth, workspace |
| `localeEvents.js` | `passbolt.locale.get`, `passbolt.locale.update-user-locale` | auth, workspace |
| `accountRecoveryEvents.js` | `passbolt.account-recovery.get-organization-policy`, `get-user-requests`, `get-request`, `review-request`, `validate-organization-private-key`, `has-user-postponed-user-setting-invitation` | workspace |
| `clipboardEvents.js` | `passbolt.clipboard.copy`, `passbolt.clipboard.copy-temporarily` | workspace |
| `exportResourcesEvents.js` | `passbolt.export-resources.export-to-file`, `passbolt.export-policies.get` | workspace |
| `favoriteEvents.js` | `passbolt.favorite.add`, `passbolt.favorite.delete` | workspace |
| `keyringEvents.js` | `passbolt.keyring.get-public-key-info-by-user`, `get-key-info`, `private.checkpassphrase`, `download-my-public-key`, `download-my-private-key`, `get-private-key` | workspace |
| `metadataEvents.js` | `passbolt.metadata.get-or-find-metadata-types-settings`, `share-missing-metadata-private-keys-with-user`, `get-or-find-metadata-keys-settings` | workspace |
| `passwordExpiryEvents.js` | `passbolt.password-expiry.get-or-find` | workspace |
| `rbacEvents.js` | `passbolt.rbacs.find-me` | workspace |
| `secretHistoryEvents.js` | `passbolt.secret-revisions.find-settings`, `save-settings`, `delete-settings`, `find-all-by-resource-id-for-display` | workspace |
| `tagEvents.js` | `passbolt.tags.find-all`, `update`, `delete`, `update-resource-tags`, `add-resources-tag` | workspace |
| `themeEvents.js` | `passbolt.themes.find-all`, `passbolt.themes.change` | workspace |
| `userEvents.js` | `passbolt.users.get-all`, `create`, `find-logged-in-user`, `update`, `update-avatar`, `update-security-token`, `delete-dry-run`, `delete`, `update-local-storage`, `resend-invite`, and `passbolt.user.update-private-key` | workspace |
| `userPassphrasePolicies.js` | `passbolt.user-passphrase-policies.find`, `passbolt.user-passphrase-policies.save` | workspace |

## Topics the desktop code emits

`src/enumerations/appEventEnumeration.js` lists the topics Background sends to Rust on its own initiative.

| Constant | Topic | Emitted by |
|---|---|---|
| `USER_LOGGED_IN` | `passbolt.auth.after-login` | `DesktopAuthenticateController` |
| `REQUIRE_MFA` | `passbolt.auth.redirect-to-mfa` | `DesktopAuthenticateController` |
| `USER_LOGGED_OUT` | `passbolt.auth.logout` | `AuthLogoutController` |
| `BACKGROUND_READY` | `passbolt.background.is-ready` | `DesktopSetAccountController`, `MainWorkspace` |
| `BACKGROUND_AUTHENTICATION_ERROR` | `passbolt.background.authentication-error` | `DesktopAuthenticateController` |
| `SAVE_ACCOUNT` | `passbolt.background.save-account` | `ImportAccountController` |
| `LOCALSTORAGE_UPDATE`, `LOCALSTORAGE_DELETE`, `LOCALSTORAGE_CLEAR` | `passbolt.background.localstorage-update`, `-delete`, `-clear` | `storagePolyfill` |
| `DOWNLOAD_FILE` | `passbolt.background.download-file` | key download, export and key rotation controllers |
| `UPDATE_THEME` | `passbolt.background.set-theme` | `ThemeEvents` |
| `UPDATE_LOCALE` | `passbolt.background.set-locale` | `LocaleEvents` |
| `UPDATE_SECURITY_TOKEN` | `passbolt.background.set-security-token` | `UserEvents` |
| `ROTATE_KEY` | `passbolt.background.rotate-private-key` | `UpdatePrivateKeyController` |
| `CLIPBOARD_SET_TEXT` | `passbolt.background.clipboard-set-text` | the `navigator.clipboard.writeText` override |
| `BACKGROUND_IMPORT`, `ERROR` | `passbolt.background.import`, `passbolt.error` | defined, not emitted by the desktop code |

Two more topics are emitted with string literals: `passbolt.background.listener-ready` by `IPCHandler.initListener`, and `passbolt.auth.after-logout` by `AuthSessionCheckService`.

## Related

- [Background polyfills](background-polyfills.md): the `chrome.*` APIs the extension code relies on.
- [Browser extension reuse](extension-reuse.md): which extension modules run, and which are replaced.
- [Storage sync](storage-sync.md): how `_passbolt_data` and the cached data reach Rendered.
- [IPC](../ipc/README.md): how Rust handles the topics above.
