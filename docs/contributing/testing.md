---
title: Testing
sidebar_position: 4
---

# Testing

Run the Rust tests and the two Jest suites, and know what each one covers before you add to it.

| Suite | Where | Runner | Environment |
|---|---|---|---|
| Rust tests | `src-tauri/tests/`, 292 tests in 5 binaries | `cargo test` | Native, real OS keyring |
| Background webview | `apps/background-webview/src/**/*.test.js` | Jest 29 | `node` |
| Rendered webview | `apps/rendered-webview/src/**/*.test.js` | Jest 29 | `jsdom` |

## Prerequisites

- The webviews built at least once (`npm run build:all`): the `RustEmbed` derives of
  `protocol_service.rs` need `apps/*/dist` to compile the test binaries, and the
  `routes_*_dist_to_embedded_asset` tests read real bundles.
- On Linux, the Tauri system libraries (WebKitGTK 4.1, libsoup 3, libappindicator) to compile, and a running Secret Service (GNOME Keyring, KWallet) for the keyring tests.

## Run the Rust tests

```bash
cargo test --manifest-path=src-tauri/Cargo.toml
```

Run one test, or the tests whose name contains a word:

```bash
cargo test --manifest-path=src-tauri/Cargo.toml request_id_is_consumed_on_first_use
cargo test --manifest-path=src-tauri/Cargo.toml csp
```

Run one test binary (`models`, `security`, `services`, `state`, `utils`):

```bash
cargo test --manifest-path=src-tauri/Cargo.toml --test services
```

Lint before you push:

```bash
cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings
```

:::caution
`tests/services/keyring_service.rs` writes to your real OS credential store, under service names
`com.passbolt.test.NAME`, one per test, and removes them in `cleanup()`. It never touches
`com.passbolt.desktop`, your real account. On macOS the Keychain may prompt; on a Linux machine
without a Secret Service these 11 tests fail.
:::

## What the Rust tests cover

All Rust tests are integration tests that import the library crate (`passbolt::...`, `src-tauri/src/lib.rs`), in five binaries that mirror `src/`: `models`, `security`, `services`, `state` and `utils`. There is no `#[cfg(test)]` module left in `src-tauri/src/`. The file-by-file list, with counts, is in [Rust test suite](../services/testing.md).

| Binary | Files | Tests | Covers |
|---|---|---|---|
| `models` | 3 | 25 | `IpcMessage`, `AllowedTopics` and reserved topics, `AccountMetadata` serde |
| `security` | 1 | 3 | Domain suffix and path traversal strings |
| `services` | 14 | 178 | Topic routing, CSP and index HTML, `passbolt://` routing, MFA, navigation state, keyring, HTTP proxy rules and redirects, OpenPGP packet reader, origin checks, filenames |
| `state` | 6 | 82 | `AppState`, `IpcState`, `NavigationState`, `AuthState`, `CookieState`, `CredentialCache` |
| `utils` | 1 | 4 | The poison-free `RwLock` |

A test file must be declared in its binary (`tests/services.rs`, `tests/models.rs`...) to run: `tests/models/account_secret.rs` is not, and never runs.

| File | Tests | Covers |
|---|---|---|
| `src/services/http_fetch_service.rs` | 19 | Destination classification (trusted domain, pwnedpasswords, look-alike hosts), which cookies and credential headers go where, cookie storage, same-origin redirections only. |
| `src/services/key_validation.rs` | 22 | The OpenPGP armor and packet reader, and the check that a rotated private key is the account key. |
| `src/services/url_validation.rs` | 11 | Origin matching: subdomain attacks, scheme and port mismatches, malformed URLs. |
| `src/services/download_service.rs` | 7 | `sanitize_filename`: traversal, absolute paths, empty names, extensions. |

:::note
`tests/security.rs` still uses the old `.passbolt.local` suffix while `config::DOMAIN_SUFFIX` is
now `.passbolt.localhost`. `valid_domain_is_accepted` asserts that `abc123.passbolt.local` ends
with `DOMAIN_SUFFIX`, which is no longer true: expect it to fail until the test is updated. The
real domain checks are covered by `tests/services/protocol_service.rs`.
:::

## Run the JavaScript tests

```bash
cd apps/background-webview && npm test
cd apps/rendered-webview && npm test
```

| Script | Runs |
|---|---|
| `npm test` | `jest` |
| `npm run test:unit` | `jest --no-cache ./src/` |
| `npm run test:coverage` | The same with `--coverage`: cobertura, lcov, html and text-summary reports. |

One file, or tests by name:

```bash
npx jest src/controllers/importAccountController.test.js
npx jest -t "<TEST NAME>"
```

Both suites also write `junit.xml` through the `jest-junit` reporter.

### Background setup

`apps/background-webview/jest.config.json` uses the `node` environment, transforms with
`@babel/env` and `@babel/plugin-transform-runtime`. Its `transformIgnorePatterns` is
`/node_modules/(.!passbolt-browser-extension)`: written as a negative lookahead without the `?`,
it matches no real path, so Babel transforms every file of `node_modules`, the extension's
ES modules included. `test/jest.setup.js` loads, in order:

- the extension's own mocks: `mockJsDomPolyfill`, `mockCryptoKey`, `mockNavigatorLocks`;
- `test/polyfill/chromePolyfill` and the app polyfills (`alarmPolyfill`, `commandPolyfill`,
  `desktopPolyfill`, `runtimePolyfill`, `storagePolyfill`, `sessionStoragePolyfill`);
- `TextEncoder` and `TextDecoder` from `text-encoding-utf-8`, `fetch` from `node-fetch`;
- a fake `window.chrome.webview` and `jest-localstorage-mock`.

Controllers that call the server use `jest-fetch-mock` (`enableFetchMocks()`).

### Rendered setup

`apps/rendered-webview/jest.config.json` uses `jsdom`, transforms with `@babel/env` and
`@babel/react`, with the same pattern for `passbolt-styleguide`
(`/node_modules/(.!passbolt-styleguide)`), so it transforms all of `node_modules` too. `test/jest.setup.js`
sets `TextEncoder`, `TextDecoder`, `fetch` and an empty `window.chrome`.

## What the JavaScript tests cover

| File | Covers |
|---|---|
| `background-webview/src/main-import.test.js`, `main-auth.test.js`, `main-workspace.test.js` | Each mode's entry point listens to the browser extension events. |
| `controllers/importAccountController.test.js` | Sending the account kit to Rust with `passbolt.background.save-account`. |
| `controllers/verifyAccountKitController.test.js`, `services/verifyAccountKitService.test.js` | Account kit checks: base64, signed message, entity, signature. |
| `controllers/desktopAuthenticateController.test.js`, `services/loginUserService.test.js` | Sign-in and the messages sent to Rust. |
| `controllers/authVerifyServerKeyDesktopController.test.js` | Server key verification in the desktop flow. |
| `controllers/authLogoutController.test.js` | Logout. |
| `controllers/desktopPassphraseStorageController.test.js` | Storing the passphrase relayed by Rust. |
| `controllers/desktopSetAccountController.test.js`, `services/workspaceAccountService.test.js` | Receiving the account kit on `passbolt.account.set-current`. |
| `controllers/downloadUserPrivateKeyController.test.js`, `downloadUserPublicKeyController.test.js` | Key downloads through `passbolt.background.download-file`. |
| `controllers/exportResourcesFilesController.test.js`, `services/exportResourcesFilesService.test.js` | Resource export. |
| `entity/AuthImportEntity/authImportEntity.test.js`, `services/authImportStorageService.test.js` | The import state between steps. |
| `polyfill/alarmPolyfill.test.js` | The `chrome.alarms` shim. |
| `background-webview/src/shared/IPCHandler.test.js` | Emit, listen and request/response correlation over Tauri events. |
| `rendered-webview/src/shared/IPCHandler.test.js` | The same for Rendered, the only test of that webview. |

The React components of `apps/rendered-webview` have no tests of their own; their behavior comes
from `passbolt-styleguide`, which is tested in its repository.

## Next steps

- [Troubleshooting](troubleshooting.md): when a test fails for an environment reason.
- [Development workflow](development-workflow.md): the full check list before a pull request.
