---
title: Testing the webviews
sidebar_position: 11
---

# Testing the webviews

This page explains how to run the Jest suites and linters of the two webview apps, how their environments are set up, and what the tests cover.

## Prerequisites

Install the dependencies of each app once:

```bash
cd apps/background-webview && npm install
cd apps/rendered-webview && npm install
```

## Run the tests

Run the scripts from each app folder.

| Script | Command | What it runs |
|---|---|---|
| `npm test` | `jest` | Every `*.test.js` under the app. |
| `npm run test:unit` | `jest --no-cache ./src/` | The tests under `src/`, without the transform cache. |
| `npm run test:coverage` | `jest --no-cache ./src/ --coverage` | The same, with coverage. |

```bash
cd apps/background-webview && npm test
cd apps/background-webview && npx jest src/services/workspaceAccountService.test.js
cd apps/rendered-webview && npm test
```

Both configs add the `jest-junit` reporter, which writes `junit.xml` in the app folder. Coverage is collected from `src/**/*.{js}`, without `*.test.js` and `*.test.data.js`, in the `cobertura`, `lcov`, `html` and `text-summary` formats.

:::note
`apps/background-webview/junit.xml` and `apps/rendered-webview/junit.xml` are committed. They are outputs of past runs, not a reference: each run overwrites them.
:::

## Background environment

`apps/background-webview/jest.config.json`:

| Setting | Value |
|---|---|
| `testEnvironment` | `node` |
| `transform` | `babel-jest` with `@babel/env` and `@babel/plugin-transform-runtime` |
| `transformIgnorePatterns` | `/node_modules/(.!passbolt-browser-extension)` |
| `setupFilesAfterEnv` | `test/jest.setup.js`, `jest-localstorage-mock` |

`test/jest.setup.js` builds a fake extension environment before each test file:

1. Loads the extension's own test mocks: `mockJsDomPolyfill`, `mockCryptoKey` and `MockNavigatorLocks` (installed as `navigator.locks` if missing).
2. Loads `test/polyfill/chromePolyfill.js`, which creates `window.chrome` with a `webview` stub (`postMessage` and `addEventListener` as `jest.fn()`) and a `runtime` with `getManifest()` returning `{manifest_version: 0}`.
3. Loads the real desktop polyfills: alarms, commands, desktop, runtime, storage, session storage. Cookies, scripting, fetch and the security lock are not loaded.
4. Sets `TextEncoder` and `TextDecoder` from `text-encoding-utf-8`, `fetch` from `node-fetch`, `navigator.onLine = true`, and aliases `global.chrome` and `global.browser` to `window.chrome`.

The setup overwrites `window.chrome.runtime` after the runtime polyfill, so tests see `manifest_version: 0` and no `version`.

`jest-localstorage-mock` provides `localStorage` and `sessionStorage`, which the storage polyfill and the main classes use. Fixtures come from `src/data/mockStorage.js` (an admin account with its key pair and passphrase) and `src/data/mockStorageUser.js`, plus the extension's `MockExtension.withConfiguredAccount()` and the styleguide's `defaultApiClientOptions()`.

### What the Background tests cover

| Test file | Subject |
|---|---|
| `src/main-import.test.js`, `main-auth.test.js`, `main-workspace.test.js` | Each main class registers the expected event modules with the right `worker`, `apiClientOptions` and account. The workspace test also checks the storage topics and `GlobalAlarmService`. |
| `src/polyfill/alarmPolyfill.test.js` | `create`, `get`, `getAll`, `clear`, `clearAll` of `AlarmsPolyfill`. |
| `src/shared/IPCHandler.test.js` | `on`, `once`, `emit`, `request`, `initListener`, `_onMessage`, `_addListener`. |
| `src/controllers/*.test.js` | `AuthLogoutController`, `AuthVerifyServerKeyDesktopController` and `DesktopServerKeyVerifier.onVerifyError`, `DesktopAuthenticateController`, `DesktopPassphraseStorageController`, `DesktopSetAccountController`, the two key download controllers, `ExportResourcesFileDesktopController`, `ImportAccountController`, `VerifyAccountKitController`. |
| `src/services/*.test.js` | `AuthImportStorageService`, `ExportResourcesFileService`, `LoginUserService` (with the extension services mocked by `jest.mock`), `VerifyAccountKitService`, `workspaceAccountService`. |
| `src/entity/AuthImportEntity/authImportEntity.test.js` | The entity schema. |

The `workspaceAccountService` tests use a small fake port that records its `once` listeners and can deliver a message, which is a convenient pattern for testing code that waits on a topic:

```js title="apps/background-webview/src/services/workspaceAccountService.test.js"
function createPort() {
  const listeners = {};
  return {
    emit: jest.fn(),
    once: jest.fn((name, callback) => {
      listeners[name] = callback;
    }),
    deliver: (name, ...args) => listeners[name](...args),
  };
}
```

## Rendered environment

`apps/rendered-webview/jest.config.json`:

| Setting | Value |
|---|---|
| `testEnvironment` | `jsdom` |
| `transform` | `babel-jest` with `@babel/env`, `@babel/react` and `@babel/plugin-transform-runtime` |
| `transformIgnorePatterns` | `/node_modules/(.!passbolt-styleguide)` |
| `setupFilesAfterEnv` | `test/jest.setup.js` |

The setup sets `TextEncoder`, `TextDecoder` and `fetch` as in Background, and creates the same `window.chrome.webview` stub.

The only Rendered test file is `src/shared/IPCHandler.test.js`, with its data in `src/shared/IPCHander.test.data.js`. The React apps, `WebviewStorage`, `Stylesheet.js` and the polyfills have no tests.

:::caution
Both `IPCHandler.test.js` files still describe the transport of the Windows app: they expect `window.chrome.webview.postMessage` to be called with a JSON string, `addEventListener("message", ...)` on `chrome.webview`, and incoming events shaped as `{data: ...}`. The current `IPCHandler` uses `emit` and `listen` from `@tauri-apps/api/event` and reads `event.payload`, and no setup file mocks `@tauri-apps/api`. Update these tests together with the handler; do not read them as a description of the current behaviour.
:::

## Lint

```bash
cd apps/background-webview && npm run lint
cd apps/rendered-webview && npm run lint
```

`npm run lint` runs two checks:

- `lint:lockfile`: `lockfile-lint` on `package-lock.json`. Packages must come from the `npm` or `github.com` hosts, over `https:` or `git+ssh:`. Background also allows the `secrets-passbolt@2.0.1-...` URL listed in its script.
- `lint:eslint`: ESLint on `src` with `.eslintrc.json`: `@babel/eslint-parser`, `eslint:recommended`, `plugin:react/recommended`, and the `jest` and `no-unsanitized` plugins. `no-unsanitized/method` and `no-unsanitized/property` are errors, which catches `innerHTML`-style injection.

`npm run lint:eslint-fix` applies the automatic fixes.

## Related

- [Bundling and embedding](bundling.md): the Babel and webpack side of the same code.
- [Background webview](background-webview.md): the classes the main tests exercise.
- [JavaScript IPC client](ipc-client.md): the current `IPCHandler` behaviour.
- [Contributing](../contributing/README.md): the Rust tests and the contribution workflow.
