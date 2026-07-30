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
| `tauri` | `2.10.3` | 2.10.3 | `isolation`, `test` | everywhere | The application framework: windows, webviews, events, the `passbolt://` asynchronous URI scheme, cookies. `isolation` enables the isolation pattern of `tauri.conf.json`. `test` enables `tauri::test` mocks; no test uses them today. |
| `tauri-plugin-opener` | `2.5.3` | 2.5.3 | default | `main.rs`, `services/navigation_service.rs` | Opens whitelisted external links in the system browser (`app.opener().open_url`). The JS side calls it through `@tauri-apps/plugin-opener`; `capabilities/rendered-webview.json` limits `opener:allow-open-url` to `help.passbolt.com`, `www.passbolt.com` and one Wikipedia page. |
| `keyring` | `3` | 3.6.3 | `apple-native`, `windows-native`, `sync-secret-service`, `crypto-rust` | `services/keyring_service.rs` | The account store on macOS (Keychain) and Linux (Secret Service over D-Bus, session encrypted with pure-Rust crypto). On Windows the service calls `PasswordVault` instead, so `windows-native` is compiled but unused. |
| `serde` | `1.0` | 1.0.228 | `derive` | `models/*.rs` | Serialization of the IPC envelope, the keyring JSON, the HTTP and download requests. |
| `serde_json` | `1.0` | 1.0.140 | default | models, services, `error.rs` | JSON values of IPC payloads and keyring entries. |
| `uuid` | `1.0` | 1.17.0 | `v4` | `state/navigation_state.rs`, services | Random origin of each webview (`passbolt://UUID.passbolt.localhost`) and request ids Rust creates. |
| `thiserror` | `2` | 2.0.12 | default | `error.rs`, `services/key_validation.rs` | The `AppError` and `KeyCheckError` enums. (1.0.69 is also in the lockfile as a transitive dependency.) |
| `log` | `0.4` | 0.4.27 | default | all services | `debug!`, `info!`, `warn!`, `error!`. |
| `env_logger` | `0.11` | 0.11.9 | default | `main.rs` | Prints the `log` records, filtered by `RUST_LOG`. |
| `rust-embed` | `8.0` | 8.7.2 | `include-exclude` | `services/protocol_service.rs`, `services/asset_service.rs` | Embeds `apps/rendered-webview/{dist,src,img}` and `apps/background-webview/dist` in the binary (read from disk in debug builds). No `include`/`exclude` attribute is used yet. |
| `url` | `2.5.8` | 2.5.8 | default | `protocol_service.rs`, `url_validation.rs`, `mfa_service.rs`, `http_fetch_service.rs` | Parses URLs for the protocol handler, origin checks, MFA detection and the HTTP proxy. |
| `dirs` | `6.0.0` | 6.0.0 | default | `services/download_service.rs` | Finds the user's Downloads folder (`dirs::download_dir()`). |
| `regex-lite` | `0.1` | 0.1.9 | default | `services/rendered_topic_service.rs` | `is_valid_uuid`: the lowercase UUID pattern request ids must match. |
| `zeroize` | `1` | 1.8.2 | `derive`, `serde` | `models/account_secret.rs`, `models/mfa_request.rs`, `state/auth_state.rs`, `state/credential_cache.rs`, `services/key_validation.rs` | Wipes the passphrase and the private key from memory: `Zeroizing`, `ZeroizeOnDrop` on `AccountSecret`. |
| `cookie` | `0.18` | 0.18.1 | default | `services/cookie_service.rs` | `SameSite` for the cookies injected into the Rendered webview before MFA. |
| `reqwest` | `0.12` | 0.12.28 | `json` | `services/http_fetch_service.rs`, `state/app_state.rs` | The HTTP client of the proxy that runs every API call of Background (`passbolt.http.fetch`), with a same-origin redirect policy. Default TLS, hence OpenSSL on Linux. |
| `base64` | `0.22` | 0.22.1 | default | `asset_service.rs`, `download_service.rs`, `key_validation.rs`, `models/download_request.rs` | Binary assets sent over IPC, downloaded files, the body of armored keys. |
| `arboard` | `3` | 3.6.1 | none (`default-features = false`) | `services/clipboard_service.rs` | Writes text to the OS clipboard (`passbolt.clipboard.copy`, `passbolt.background.clipboard-set-text`). Image support is off. |

A commented line keeps `tauri-plugin-devtools = "2.1.0"` disabled: "tracing subscriber saturates
main thread".

### Platform dependencies

| Crate | Target | Declared | Locked | Features | Purpose |
|---|---|---|---|---|---|
| `objc2` | macOS | `0.6` | 0.6.1 | default | Objective-C runtime calls of `services/webview_security.rs`: `class_replaceMethod` on `WKContentView` to remove the context menu. |
| `objc2-web-kit` | macOS | `0.3` | 0.3.1 | default | Typed `WKWebView` to turn off back/forward gestures, magnification and link preview. |
| `windows` | Windows | `0.61` | 0.61.3 | `Security_Credentials` | `PasswordVault` and `PasswordCredential` in `keyring_service.rs`: no 2560-byte limit, unlike Win32 `CredWrite`. |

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
