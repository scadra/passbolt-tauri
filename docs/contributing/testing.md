---
title: Testing
sidebar_position: 4
---

# Testing

Run the Rust tests and the two Jest suites, and know what each one covers before you add to it.

| Suite | Where | Runner | Environment |
|---|---|---|---|
| Rust integration tests | `src-tauri/tests/` | `cargo test` | Native, real OS keyring |
| Rust unit tests | `#[cfg(test)]` modules in `src-tauri/src/services/` | `cargo test` | Native |
| Background webview | `apps/background-webview/src/**/*.test.js` | Jest 29 | `node` |
| Rendered webview | `apps/rendered-webview/src/**/*.test.js` | Jest 29 | `jsdom` |

## Prerequisites

- The webviews built at least once (`npm run build:all`): the `RustEmbed` derives of
  `protocol_service.rs` need `apps/*/dist` to compile the test binaries, and the
  `routes_*_dist_to_embedded_asset` tests read real bundles.
- On Linux, a running Secret Service (GNOME Keyring, KWallet) for the keyring tests.

## Run the Rust tests

```bash
cargo test --manifest-path=src-tauri/Cargo.toml
```

Run one test, or the tests whose name contains a word:

```bash
cargo test --manifest-path=src-tauri/Cargo.toml request_id_is_consumed_on_first_use
cargo test --manifest-path=src-tauri/Cargo.toml csp
```

Run one integration test binary (`models`, `security`, `services`, `state`):

```bash
cargo test --manifest-path=src-tauri/Cargo.toml --test services
```

Lint before you push:

```bash
cargo clippy --manifest-path=src-tauri/Cargo.toml
```

:::caution
`tests/services/keyring_service.rs` writes to your real OS credential store, under service names
`com.passbolt.test.NAME`, one per test, and removes them in `cleanup()`. It never touches
`com.passbolt.desktop`, your real account. On macOS the Keychain may prompt; on a Linux machine
without a Secret Service these 11 tests fail.
:::

## What the Rust tests cover

The integration tests import the library crate (`passbolt::...`, `src-tauri/src/lib.rs`), in four
binaries that mirror `src/`.

| File | Tests | Covers |
|---|---|---|
| `tests/models/ipc_message.rs` | 6 | `IpcMessage`: `new`, `success` and `error` responses (the `requestId` becomes the topic), camelCase deserialization from JS, `None` fields omitted. |
| `tests/models/messaging.rs` | 8 | `AllowedTopics`: module and native topics allowed, unknown topics refused, reserved topics refused from Rendered. |
| `tests/security.rs` | 3 | Domain suffix and path traversal checks, see the note below. |
| `tests/services/background_topic.rs` | 14 | `BackgroundTopicService`: ready flags, the two-hop passphrase relay, after-login and MFA passphrase extraction, logout, one-shot response forwarding, RBAC interception, buffering while Rendered is not ready, import rollback on authentication error. |
| `tests/services/rendered_topic.rs` | 11 | `RenderedTopicService`: whitelist, `requestId` UUID validation and registration, ready flag and draining, RBAC interception, one-shot request/response. |
| `tests/services/uuid_validation.rs` | 6 | `is_valid_uuid`: lowercase v1-5 UUIDs only. |
| `tests/services/ipc_listener_service.rs` | 7 | `parse_ipc_payload`: valid, minimal, full payloads; empty, topic-less, invalid JSON and arrays refused. |
| `tests/services/local_folder_service.rs` | 29 | The generated `index-*.html` and the CSP of each webview and mode: bundles, `instance-uuid` meta, `frame-src` of the isolation iframe, `connect-src` never including the API domain in Rendered, `img-src` per mode, `default-src 'none'`, `form-action 'none'`. |
| `tests/services/protocol_service.rs` | 14 | `passbolt://` routing: dynamic index, embedded assets, MIME types, 403 on traversal and foreign domains, 404 on unknown UUIDs and missing files. |
| `tests/services/webview_service.rs` | 8 | `build_webview_url` for each webview and mode. |
| `tests/services/navigation_service.rs` | 9 | The Rendered navigation guard: external URLs blocked, MFA allowlist, MFA completion, session expiry on `/auth/login`. |
| `tests/services/mfa_service.rs` | 10 | `is_mfa_url` (TOTP, YubiKey, Duo), `has_mfa_completed`, `build_mfa_url`. |
| `tests/services/keyring_service.rs` | 11 | `KeyringService` CRUD on the real keyring: create, read, update theme, locale, security token and private key, remove. |
| `tests/state/app_state.rs` | 14 | `AppState`: one-shot request ids, pending requests with their original topic, pending messages in order, passphrase taken once, mode transitions, trusted domain, `reset_for_navigation`, pending import, request directions. |
| `tests/state/credential_cache.rs` | 7 | `CredentialCache`: set, get, atomic clear, `with_secret` without clone, private key replacement. |

Unit tests inside the services:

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
