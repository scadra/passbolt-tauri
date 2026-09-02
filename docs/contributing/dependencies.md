---
title: Dependencies
sidebar_position: 5
---

# Dependencies

Every crate and npm package the project declares, the version it resolves to and what it does
here.

"Declared" is the requirement in `Cargo.toml` or `package.json`; "Locked" is the version of
`src-tauri/Cargo.lock` or of the `package-lock.json` next to it. The "Used in" column comes from
the imports of the code: a package no file imports says so.

## Rust: `src-tauri/Cargo.toml`

The crate is `passbolt` 0.1.0, edition 2021, `rust-version = "1.80.0"`. It builds a library
(`src-tauri/src/lib.rs`, used by the tests) and the binary (`src-tauri/src/main.rs`).

### Build dependencies

| Crate | Declared | Locked | Features | Purpose |
|---|---|---|---|---|
| `tauri-build` | `2.5.6` | 2.5.6 | `isolation` | `build.rs` calls `tauri_build::build()`: generates the context, the capability schemas and bundles the isolation iframe of `src/isolation/`. |

### Dependencies

| Crate | Declared | Locked | Features | Used in | Purpose |
|---|---|---|---|---|---|
| `tauri` | `2.10.3` | 2.10.3 | `isolation`, `test`, `devtools`, `tray-icon`, `image-png`, `image-ico` | everywhere | The application framework: windows, webviews, events, the `passbolt://` asynchronous URI scheme, cookies, the tray icon and its menu. `isolation` enables the isolation pattern of `tauri.conf.json`. `tray-icon` enables `TrayIconBuilder` (`services/tray_service.rs`); `image-png` and `image-ico` let it load the icon files. `devtools` allows the DevTools in release builds too; the builders still pass `devtools(cfg!(debug_assertions))`. `test` enables `tauri::test` mocks; no test uses them today. |
| `tauri-plugin-opener` | `2.5.3` | 2.5.3 | default | `main.rs`, `services/navigation_service.rs`, `services/topics/rendered_handlers.rs` | Opens whitelisted external links and the getting-started page in the system browser (`app.opener().open_url`). The JS side calls it through `@tauri-apps/plugin-opener`; `capabilities/rendered-webview.json` and `capabilities/tray-popup.json` scope `opener:allow-open-url`, next to `opener:default`. |
| `keyring` | `3` | 3.6.3 | `apple-native`, `windows-native`, `sync-secret-service`, `crypto-rust` | `services/keyring_service.rs` | The account store on macOS (Keychain) and Linux (Secret Service over D-Bus, session encrypted with pure-Rust crypto). On Windows the service calls `PasswordVault` instead, so `windows-native` is compiled but unused. |
| `serde` | `1.0` | 1.0.228 | `derive` | `models/*.rs` | Serialization of the IPC envelope, the keyring JSON, the HTTP and download requests. |
| `serde_json` | `1.0` | 1.0.140 | default | models, services, `error.rs` | JSON values of IPC payloads and keyring entries. |
| `uuid` | `1.0` | 1.17.0 | `v4` | `state/navigation_state.rs`, services | Random origin of each webview (`passbolt://UUID.passbolt.localhost`) and request ids Rust creates. |
| `thiserror` | `2` | 2.0.12 | default | `error.rs`, `services/key_validation.rs` | The `AppError` and `KeyCheckError` enums. (1.0.69 is also in the lockfile as a transitive dependency.) |
| `log` | `0.4` | 0.4.27 | default | all services, `state/` | `trace!`, `debug!`, `info!`, `warn!`, `error!`. |
| `env_logger` | `0.11` | 0.11.9 | default | `main.rs`, `services/debug_service.rs` | Prints the `log` records, filtered by `RUST_LOG`, in every build. |
| `rust-embed` | `8.0` | 8.7.2 | `include-exclude` | `services/protocol_service.rs`, `services/asset_service.rs` | Embeds `apps/rendered-webview/{dist,src,img}` and `apps/background-webview/dist` in the binary (read from disk in debug builds). No `include`/`exclude` attribute is used yet. |
| `url` | `2.5.8` | 2.5.8 | default | `protocol_service.rs`, `url_validation.rs`, `mfa_service.rs`, `http_fetch_service.rs` | Parses URLs for the protocol handler, origin checks, MFA detection and the HTTP proxy. |
| `dirs` | `6.0.0` | 6.0.0 | default | `services/download_service.rs` | Finds the user's Downloads folder (`dirs::download_dir()`). |
| `regex-lite` | `0.1` | 0.1.9 | default | `services/rendered_topic_service.rs` | `is_valid_uuid`: the lowercase UUID pattern request ids must match. |
| `zeroize` | `1` | 1.8.2 | `derive`, `serde` | `models/account_secret.rs`, `models/mfa_request.rs`, `state/auth_state.rs`, `state/credential_cache.rs`, `services/key_validation.rs` | Wipes the passphrase and the private key from memory: `Zeroizing`, `ZeroizeOnDrop` on `AccountSecret`. |
| `cookie` | `0.18` | 0.18.1 | default | `services/cookie_service.rs` | `SameSite` for the cookies injected into the Rendered webview before MFA. |
| `reqwest` | `0.12` | 0.12.28 (0.13.2 also locked, as a transitive dependency) | `json` | `services/http_fetch_service.rs`, `state/app_state.rs` | The HTTP client of the proxy that runs every API call of Background (`passbolt.http.fetch`), with a same-origin redirect policy. Default TLS, hence OpenSSL on Linux. |
| `base64` | `0.22` | 0.22.1 | default | `asset_service.rs`, `download_service.rs`, `key_validation.rs`, `models/download_request.rs` | Binary assets sent over IPC, downloaded files, the body of armored keys. |
| `arboard` | `3` | 3.6.1 | none (`default-features = false`) | `services/clipboard_service.rs` | Writes text to the OS clipboard (`passbolt.clipboard.copy`, `passbolt.background.clipboard-set-text`). Image support is off. |

A commented line keeps `tauri-plugin-devtools = "2.1.0"` disabled: "tracing subscriber saturates
main thread".

### Platform dependencies

| Crate | Target | Declared | Locked | Features | Purpose |
|---|---|---|---|---|---|
| `objc2` | macOS | `0.6` | 0.6.1 | default | Objective-C runtime calls of `services/webview_security.rs`: `class_replaceMethod` on `WKContentView` to remove the context menu. |
| `objc2-web-kit` | macOS | `0.3` | 0.3.1 | default | Typed `WKWebView` to turn off back/forward gestures, magnification and link preview. |
| `windows` | Windows | `0.61` | 0.61.3 | `Security_Credentials` | `PasswordVault` and `PasswordCredential` in `keyring_service.rs`: no 2560-byte limit, unlike Win32 `CredWrite`. Also `windows::core::Interface` to cast the WebView2 settings interfaces. |
| `webview2-com` | Windows | `0.38` | 0.38.2 | default | The WebView2 COM interfaces (`ICoreWebView2Settings` to `ICoreWebView2Settings6`) that `apply_windows_settings` in `services/webview_security.rs` uses to turn off context menus, accelerator keys, autofill, password autosave, DevTools and more. |

### Features and profile

| Item | Value | Purpose |
|---|---|---|
| `[features] default` | `["custom-protocol"]` | Always on. |
| `custom-protocol` | `["tauri/custom-protocol"]` | Serves the frontend from the binary in production builds. Marked "DO NOT REMOVE". |
| `[profile.release]` | `panic = "abort"`, `codegen-units = 1`, `lto = true`, `opt-level = "s"`, `strip = true` | Small release binaries. |

## npm: root `package.json`

The root project (`passbolt-desktops` 0.1.0, `"type": "module"`) carries the Tauri CLI and the
template's Vite setup.

| Package | Kind | Declared | Locked | Purpose |
|---|---|---|---|---|
| `@tauri-apps/cli` | dev | `^2` | 2.5.0 | The `tauri` command of every `tauri:*` script. |
| `@tauri-apps/api` | prod | `^2` | 2.5.0 | Not imported by root code; the webviews have their own copy. |
| `@tauri-apps/plugin-opener` | prod | `^2` | 2.3.0 | Not imported by root code; the Rendered webview has its own copy. |
| `react` | prod | `^18.3.1` | 18.3.1 | Template leftover: no root code uses it. The UI runs React 17 from `apps/rendered-webview`. |
| `react-dom` | prod | `^18.3.1` | 18.3.1 | Template leftover, as above. |
| `vite` | dev | `^6.0.3` | 6.3.5 | `npm run dev`, the `beforeDevCommand` of `tauri dev` (port 1420). No window loads it. |
| `@vitejs/plugin-react` | dev | `^4.3.4` | 4.6.0 | The React plugin of `vite.config.js`. |
| `husky` | dev | `^9.1.7` | 9.1.7 | Installs the Git hooks of `.husky/` through the `prepare` script: `pre-push` runs both lints and `cargo clippy -- -D warnings`. |

## npm: `apps/background-webview/package.json`

`background-webview` 2.1.0, AGPL-3.0.

### Dependencies

| Package | Declared | Locked | Used in | Purpose |
|---|---|---|---|---|
| `passbolt-browser-extension` | `5.11.1` (exact) | 5.11.1 | 62 files: `main-*.js`, controllers, services, events, tests | The Passbolt extension's background code: controllers, services, entities, OpenPGP helpers, and its test mocks. The heart of the worker. |
| `passbolt-styleguide` | `^5.11.3` | 5.11.3 | 14 files, `webpack.config.js` | Shared code imported by the extension, and the locales copied to `dist/locales`. |
| `openpgp` | `^6.1.1` | 6.1.1 | through `passbolt-browser-extension` | OpenPGP.js: decryption, signatures, key checks. No file of the app imports it directly. |
| `@tauri-apps/api` | `^2.6.0` | 2.6.0 | `src/shared/IPCHandler.js`, `src/polyfill/storagePolyfill.js` | `listen` and `emit` of `@tauri-apps/api/event`: the IPC with Rust. |
| `buffer` | `^6.0.3` | 6.0.3 | `services/verifyAccountKitService.js`, `webpack.config.js` | `Buffer` in the browser; the webpack fallback for `buffer`. |
| `stream-browserify` | `^3.0.0` | 3.0.0 | `webpack.config.js` | The webpack fallback for `stream`. |
| `validator` | `^13.7.0` | 13.15.35 | `services/verifyAccountKitService.js` | `Validator.isBase64` on the account kit. |
| `@babel/core` | `^7.23.3` | 7.27.4 | Jest transform | Babel, used by `babel-jest`. |
| `@babel/preset-react` | `^7.22.15` | 7.27.1 | `.eslintrc.json` | JSX parsing for ESLint. |
| `formdata-node` | `^6.0.3` | 6.0.3 | none | No file of the app imports it. |
| `setimmediate` | `^1.0.5` | 1.0.5 | none | No file of the app imports it. |
| `build` | `^0.1.4` | 0.1.4 | none | No file imports it; probably added by mistake (`npm install build`). |
| `run` | `^1.5.0` | 1.5.0 | none | No file imports it; probably added by mistake. |
| `npm` | `^11.12.1` | 11.12.1 | none | No file imports it; probably added by mistake. |

:::note
The code also imports `uuid` (`IPCHandler.js`, tests) and the tests `node-fetch`, which are not
declared: npm installs them as dependencies of other packages (`uuid` locks to 8.3.2 here).
Declare them if you rely on them in new code.
:::

### Dev dependencies

| Package | Declared | Locked | Purpose |
|---|---|---|---|
| `webpack` | `^5.94.0` | 5.99.9 | Bundles `index-import.js`, `index-auth.js`, `index-workspace.js`. |
| `webpack-cli` | `^5.1.4` | 5.1.4 | The `webpack` command of `build` and `build-watch`. |
| `copy-webpack-plugin` | `^11.0.0` | 11.0.0 | Copies the styleguide locales to `dist/locales/passbolt-LOCALE/common.json`. |
| `replace-in-file-webpack-plugin` | `^1.0.6` | 1.0.6 | Rewrites the locale paths inside the built bundles. |
| `clean-webpack-plugin` | `^4.0.0` | 4.0.0 | Not used by `webpack.config.js`. |
| `@babel/preset-env` | `^7.21.5` | 7.27.2 | `.babelrc` and the Jest transform. |
| `@babel/plugin-transform-runtime` | `^7.26.10` | 7.27.4 | Jest transform (async functions). |
| `@babel/eslint-parser` | `^7.22.15` | 7.27.5 | ESLint parser. |
| `eslint` | `^8.50.0` | 8.57.1 | `lint:eslint`. |
| `eslint-plugin-import` | `^2.28.1` | 2.32.0 | Installed; not listed in `.eslintrc.json` plugins. |
| `eslint-plugin-jest` | `^27.4.0` | 27.9.0 | Jest globals and rules. |
| `eslint-plugin-no-unsanitized` | `^4.0.2` | 4.1.2 | Forbids unsanitized DOM sinks. |
| `eslint-plugin-react` | `^7.33.2` | 7.37.5 | `plugin:react/recommended`. |
| `jest` | `^29.5.0` | 29.7.0 | Test runner. |
| `jest-environment-jsdom` | `^29.5.0` | 29.7.0 | Installed; the suite runs in the `node` environment. |
| `jest-fetch-mock` | `^3.0.3` | 3.0.3 | `enableFetchMocks()` in controller tests. |
| `jest-junit` | `^15.0.0` | 15.0.0 | Writes `junit.xml`. |
| `jest-localstorage-mock` | `^2.4.26` | 2.4.26 | `localStorage` in the `node` environment (`setupFilesAfterEnv`). |
| `jest-webextension-mock` | `^3.8.9` | 3.9.1 | Not referenced by the config or the tests. |
| `text-encoding-utf-8` | `^1.0.2` | 1.0.2 | `TextEncoder`/`TextDecoder` in `test/jest.setup.js`. |
| `lockfile-lint` | `^4.14.1` | 4.14.1 | `lint:lockfile`, see below. |

## npm: `apps/rendered-webview/package.json`

`rendered-webview` 2.0.1, AGPL-3.0.

### Dependencies

| Package | Declared | Locked | Used in | Purpose |
|---|---|---|---|---|
| `passbolt-styleguide` | `^5.11.3` | 5.11.3 | `App*.js`, components, `webpack.config.js` | The whole Passbolt UI: React components, contexts, SVGs, CSS themes, fonts and locales. |
| `react` | `17.0.2` (exact) | 17.0.2 | 10 files | The React version the styleguide expects; webpack aliases it so only one copy is bundled. |
| `react-dom` | `17.0.2` (exact) | 17.0.2 | `index-*.js` | `ReactDOM.render`. |
| `react-router-dom` | `^5.2.0` | 5.3.4 | `App*.js` | `BrowserRouter`, `Route`, `Switch`. |
| `react-i18next` | `^11.8.5` | 11.18.6 | 2 files | Translations, through the styleguide's `TranslationProvider`. |
| `prop-types` | `^15.8.1` | 15.8.1 | 6 files | Component props validation. |
| `uuid` | `^9.0.0` | 9.0.1 | `src/shared/IPCHandler.js` | Request ids of `port.request`. |
| `@tauri-apps/api` | `^2.6.0` | 2.6.0 | `src/shared/IPCHandler.js` | `listen` and `emit` for the IPC with Rust. |
| `@tauri-apps/plugin-opener` | `^2.4.0` | 2.4.0 | `src/polyfill/externalLinkPolyfill.js` | `openUrl` for external links. |
| `copy-webpack-plugin` | `^12.0.0` | 12.0.2 | `webpack.config.js` | Copies locales, `build/css/themes` and `src/fonts` of the styleguide to `dist/`. A build tool listed under `dependencies`. |

### Dev dependencies

| Package | Declared | Locked | Purpose |
|---|---|---|---|
| `webpack` | `^5.94.0` | 5.99.9 | Bundles `index-import.js`, `index-auth.js`, `index-workspace.js` and `index-tray.js` (`mode: 'development'`, inline source maps). |
| `webpack-cli` | `^5.1.4` | 5.1.4 | The `webpack` command. |
| `babel-loader` | `^9.1.2` | 9.2.1 | Transpiles the sources and `passbolt-styleguide` with `@babel/react`. |
| `@svgr/webpack` | `^8.1.0` | 8.1.0 | Imports SVG files as React components (`LogoSVG`), keeping `viewBox`, ids and titles. |
| `replace-in-file-webpack-plugin` | `^1.0.6` | 1.0.6 | Rewrites `/webAccessibleResources/` and locale paths in the bundles. |
| `html-webpack-plugin` | `^5.5.0` | 5.6.3 | Not used: Rust generates the HTML (`local_folder_service.rs`). |
| `serialize-javascript` | `^6.0.2` | 6.0.2 | Not imported directly. |
| `@babel/core` | `^7.26.10` | 7.28.0 | Babel. |
| `@babel/preset-env` | `^7.26.9` | 7.28.0 | Jest transform. |
| `@babel/preset-react` | `^7.26.3` | 7.27.1 | `.babelrc`, Jest transform, ESLint. |
| `@babel/plugin-transform-runtime` | `^7.26.10` | 7.28.0 | Jest transform. |
| `@babel/runtime` | `^7.27.0` | 7.29.2 | Helpers required by `transform-runtime`. |
| `@babel/runtime-corejs3` | `^7.27.0` | 7.28.0 | Not referenced by the configs. |
| `@babel/eslint-parser` | `^7.27.0` | 7.28.0 | ESLint parser. |
| `eslint`, `eslint-plugin-import`, `eslint-plugin-jest`, `eslint-plugin-no-unsanitized`, `eslint-plugin-react` | as Background | 8.57.1, 2.32.0, 27.9.0, 4.1.2, 7.37.5 | Same lint setup as Background. |
| `jest` | `^29.5.0` | 29.7.0 | Test runner. |
| `jest-environment-jsdom` | `^29.6.2` | 29.7.0 | The `jsdom` environment of the suite. |
| `jest-junit` | `^15.0.0` | 15.0.0 | Writes `junit.xml`. |
| `text-encoding-utf-8` | `^1.0.2` | 1.0.2 | `TextEncoder`/`TextDecoder` in `test/jest.setup.js`. |
| `lockfile-lint` | `^4.14.1` | 4.14.1 | `lint:lockfile`. |

## npm: `website/package.json`

The documentation site, see [Writing the docs](writing-the-docs.md).

| Package | Locked | Purpose |
|---|---|---|
| `@docusaurus/core`, `@docusaurus/preset-classic` | 3.9.2 | The site generator and its docs, theme and sitemap. |
| `@docusaurus/theme-mermaid` | 3.9.2 | Renders the ` ```mermaid ` blocks. |
| `@fontsource-variable/inter` | 5.2.8 | The Inter font. |
| `@mdx-js/react`, `clsx`, `prism-react-renderer`, `react`, `react-dom` | 3.1.0, 2.1.1, 2.4.1, 18.3.1, 18.3.1 | Docusaurus peers; Prism themes for code blocks. |

An `overrides` entry pins `webpackbar` to 7.0.0.

## Lockfile linting

Both webviews check their `package-lock.json` with
[lockfile-lint](https://github.com/lirantal/lockfile-lint) before ESLint (`npm run lint`). It
fails if a package resolves from a host or scheme you did not expect: a tampered lockfile
pointing at an attacker's tarball is a classic supply-chain attack.

```bash
cd apps/background-webview && npm run lint:lockfile
```

| Option | Background | Rendered | Meaning |
|---|---|---|---|
| `--path` | `package-lock.json` | `package-lock.json` | The lockfile to check. |
| `--allowed-hosts` | `npm github.com` | `npm github.com` | Only `registry.npmjs.org` (alias `npm`) and `github.com`. |
| `--allowed-schemes` | `"https:" "git+ssh:"` | `"https:" "git+ssh:"` | No `http:`, no `file:`. |
| `--empty-hostname` | `false` | `false` | Refuse entries without a host. |
| `--allowed-urls` | `"secrets-passbolt@2.0.1-ccce02543c135b0d92f69a70e960d634e7d64609@"` | none | Meant for the Git dependency `secrets-passbolt`. |

`secrets-passbolt` resolves to `git+ssh://git@github.com/passbolt/secrets.js.git#09b5a801...`,
which already passes the host and scheme rules. The `--allowed-urls` value is not a URL and does
not match that entry, so it is probably stale.

The webviews' `.npmrc` adds `ignore-scripts=true`: no install script of any dependency runs. The
root project has no lockfile lint and no `.npmrc`.

## Related

- [Get started](../getting-started/README.md): the installation page explains where `passbolt-browser-extension` and
  `passbolt-styleguide` come from.
- [Testing](testing.md): the Jest setups that use the test dependencies.
- [Troubleshooting](troubleshooting.md): lockfile and install errors.
