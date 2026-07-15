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
| `src/events/` | 17 desktop event modules that bind topics to controllers. |
| `src/controllers/` | 13 desktop controllers that replace or wrap extension controllers. |
| `src/services/` | Desktop services: login, account kit check, export, workspace account, alarms. |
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

Rust writes the account to the OS keyring, switches to auth mode and navigates both webviews. It keeps the Rendered `requestId` and answers it with `SUCCESS` once the new Background announces `passbolt.background.is-ready`.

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
3. Calls `listen()`, which reads the account back with `GetLegacyAccountService.get()`, builds `apiClientOptions` with `BuildApiClientOptionsService.buildFromAccount`, and registers `AuthEvents`, `ConfigEvents`, `LocaleEvents`, `DesktopEvents` and `OrganizationSettingsEvents`.

`DesktopSetAccountController.initAccount()` does the account setup that both auth and workspace modes need:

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
```

`InitPassboltDataLocalStorageService.initPassboltData` writes an empty `_passbolt_data` object to `localStorage`, adds the account with the extension's `AccountModel.add`, then reloads the extension's `LocalStorage`. `AccountModel.add` writes through `chrome.storage.local`, which the [storage sync](storage-sync.md) copies to Rendered.

### Sign in

The Rendered login form sends `passbolt.auth.login` with the passphrase. `DesktopAuthenticateController.exec` runs:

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
  BG->>BG: DesktopSetAccountController.initAccount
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

### Server key checks

`AuthEvents` binds the server key topics:

| Topic | Controller |
|---|---|
| `passbolt.auth.verify-server-key` | `AuthVerifyServerKeyDesktopController` |
| `passbolt.auth.get-server-key` | extension `GetServerKeyController` |
| `passbolt.auth.replace-server-key` | extension `ReplaceServerKeyController` |
| `passbolt.auth.verify-passphrase` | extension `CheckPassphraseController` |
| `passbolt.auth.post-login-redirect` | answers `SUCCESS` and does nothing else |

`AuthVerifyServerKeyDesktopController` wraps the extension's `AuthVerifyServerKeyController` in a subclass, `DesktopServerKeyVerifier`. It changes two behaviours:

- When the server answers that there is "no user associated" with the key, the extension would hand the tab over to the server page. The desktop app has no tab, so it throws an `AccountNotFoundError` with a message that asks the user to import the account again.
- When the verify fails with "x-gpgauth-authenticated should be set to false during the verify stage", a session is still open: it calls `AuthModel.logout()` and retries once.
