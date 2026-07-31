---
title: Repository layout
sidebar_position: 3
---

# Repository layout

This page lists every top-level folder of the repository and every module of the Rust crate, so you know where to look.

## Top-level folders and files

| Path | Content |
|---|---|
| `apps/background-webview/` | The hidden webview: three entry points `index-import.js`, `index-auth.js`, `index-workspace.js`, its `src/` (controllers, events, polyfills, services, `shared/IPCHandler.js`), Jest tests, and a webpack config that writes `dist/background-{import,auth,workspace}.js`. |
| `apps/rendered-webview/` | The visible webview: three entry points, `src/` (`AppImport.js`, `AppAuthentication.js`, `AppWorkspace.js`, components, polyfills, `js/Stylesheet.js`, `shared/IPCHandler.js`), `img/`, `fonts/`, and a webpack config that writes `dist/rendered-{import,auth,workspace}.js` plus `dist/themes/`, `dist/fonts/` and `dist/locales/`. |
| `src/isolation/` | The Tauri isolation application: `index.html` and `index.js`, which defines `window.__TAURI_ISOLATION_HOOK__`. |
| `src-tauri/` | The Rust crate (see below), `tauri.conf.json`, `capabilities/`, `icons/`, `build.rs`, `tests/`. |
| `docs/` | This documentation, as Markdown. |
| `website/` | The Docusaurus site that publishes `docs/` (`docusaurus.config.js`, `sidebars.js`). |
| `.github/workflows/docs.yml` | Builds the site on each change of `docs/` or `website/` and deploys it to GitHub Pages from `master`. |
| `tauri/` | Earlier notes (`Home.md`, `architecture/`, `security/`). |
| `plans/` | Working notes of past changes. |
| `public/` | Default Vite images (`tauri.svg`, `vite.svg`). |
| `package.json` | Root scripts: `tauri:dev`, `tauri:dev:debug`, `tauri:dev:trace`, `tauri:dev:release`, `build:all`, `build:webviews`, `account:delete:macos`. |
| `vite.config.js` | Vite dev server on port 1420, used by `beforeDevCommand` of `tauri.conf.json`. |
| `CLAUDE.md` | Notes for AI assistants. Parts of it predate the split of the services; the code wins. |

## The Rust crate

The package is named `passbolt`. `src-tauri/src/lib.rs` makes it a library that `main.rs` and the integration tests import as `passbolt::...`.

```text
src-tauri/
├── Cargo.toml            dependencies, features, release profile
├── build.rs              tauri_build::build()
├── tauri.conf.json       Tauri configuration
├── capabilities/         background-webview.json, rendered-webview.json
├── icons/
├── tests/                integration tests: models, security, services, state
└── src/
    ├── main.rs           bootstrap
    ├── lib.rs            define_topics! macro, module list
    ├── config.rs         constants and platform URL helpers
    ├── error.rs          AppError
    ├── plugins/          placeholder
    ├── state/            AppState and sub-states
    ├── models/           IPC envelope and payload types
    ├── topics/           33 topic modules
    └── services/         routing, domain and infrastructure services
```

### `src/` modules

| Module | Content |
|---|---|
| `main.rs` | `main()`, the `debug_ping` command, `determine_initial_mode()`. |
| `lib.rs` | The `define_topics!` macro and `pub mod config, error, state, models, topics, services`. |
| `config.rs` | `PROTOCOL_SCHEME`, `DOMAIN_SUFFIX`, webview labels, the four IPC event names, the native topic constants, `browser_url()`, `browser_origin()`, `ipc_connect_src()`, `isolation_frame_src()`, `to_navigation_url()`. |
| `error.rs` | The `AppError` enum. |
| `plugins/mod.rs` | Empty: `// Plugins will be added here as needed.` |

### `state/`

| File | Type | Role |
|---|---|---|
| `app_state.rs` | `AppState` | Root of the state, managed by Tauri. |
| `app_mode.rs` | `AppMode` | `Import`, `Auth`, `Workspace`. |
| `ipc_state.rs` | `IpcState`, `ClaimedResponse` | Request IDs, pending requests, buffered messages. |
| `navigation_state.rs` | `NavigationState` | Ready flags, mode, trusted domain, UUIDs, MFA and import flags. |
| `auth_state.rs` | `AuthState` | Passphrase relay between auth and workspace. |
| `cookie_state.rs` | `CookieState` | Session cookies of the trusted domain. |
| `credential_cache.rs` | `CredentialCache` | In-memory copy of the keyring entries. |

See [Application state](application-state.md).

### `models/`

| File | Type |
|---|---|
| `ipc_message.rs` | `IpcMessage`, the wire envelope (`topic`, `status`, `message`, `requestId`, `withMultipleParam`), and `unwrap_ipc_array()`. |
| `messaging.rs` | `AllowedTopics`: the whitelist and the reserved topics. |
| `account_metadata.rs` | `AccountMetadata`, `SecurityToken`. |
| `account_secret.rs` | `AccountSecret` (`user_id`, `user_private_armored_key`), zeroized on drop. |
| `clipboard_request.rs`, `download_request.rs`, `http_fetch_request.rs`, `fetch_response.rs`, `mfa_request.rs`, `rbac_entry.rs` | Payloads of the native topics. |

### `topics/`

33 modules, one per area (`account_topics.rs`, `resource_topics.rs`, `secret_topics.rs`, ...). Each declares its constants with `define_topics!`, which generates a struct with `pub const` strings and a `values()` method. The whole list is described in the [IPC section](../ipc/README.md).

### `services/`

`services/mod.rs` groups the services in four families:

| Family | Modules |
|---|---|
| Topic routing | `topics/` (`handlers.rs`, `background_handlers.rs`, `rendered_handlers.rs`), `rendered_topic_service.rs`, `background_topic_service.rs` |
| Domain services | `auth_service.rs`, `account_service.rs`, `settings_service.rs`, `mfa_service.rs`, `rbac_service.rs`, `http_fetch_service.rs`, `cookie_service.rs`, `clipboard_service.rs`, `download_service.rs`, `asset_service.rs` |
| Infrastructure | `webview_service.rs`, `ipc_listener_service.rs`, `protocol_service.rs`, `local_folder_service.rs`, `navigation_service.rs`, `keyring_service.rs` |
| Platform utilities | `webview_security.rs`, `url_validation.rs`, `key_validation.rs` |

Each service is documented in the [services section](../services/README.md).

### `tests/`

`tests/models.rs`, `tests/services.rs`, `tests/state.rs` and `tests/security.rs` are integration test crates; each includes the files of its folder (`tests/services/protocol_service.rs`, `tests/state/credential_cache.rs`, ...). Some services also have unit tests in their own file. Run them all with `cargo test --manifest-path=src-tauri/Cargo.toml`.

## Related

- [Overview](overview.md)
- [Tauri configuration](tauri-configuration.md)
- [Contributing](../contributing/README.md)
