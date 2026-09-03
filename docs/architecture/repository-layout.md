---
title: Repository layout
sidebar_position: 3
---

# Repository layout

This page lists every top-level folder of the repository, the tooling files, and every module of the Rust crate, so you know where to look.

## Top-level folders and files

| Path | Content |
|---|---|
| `apps/background-webview/` | The hidden webview: three entry points `index-import.js`, `index-auth.js`, `index-workspace.js`, its `src/` (controllers, events, polyfills, services, `shared/IPCHandler.js`, `shared/Logger.js`), Jest tests, and a webpack config that writes `dist/background-{import,auth,workspace}.js`. |
| `apps/rendered-webview/` | The visible webview and the tray popup: four entry points (`index-import.js`, `index-auth.js`, `index-workspace.js`, `index-tray.js`), `src/` (`AppImport.js`, `AppAuthentication.js`, `AppWorkspace.js`, components, contexts, polyfills, `js/Stylesheet.js`, `shared/IPCHandler.js`, `shared/WebviewStorage.js`, `shared/Logger.js`, `topics/trayTopics.js`), `img/`, `fonts/`, and a webpack config that writes `dist/rendered-{import,auth,workspace,tray}.js` plus `dist/themes/`, `dist/fonts/` and `dist/locales/`. |
| `src/isolation/` | The Tauri isolation application: `index.html` and `index.js`, which defines `window.__TAURI_ISOLATION_HOOK__`. |
| `src-tauri/` | The Rust crate (see below), `tauri.conf.json`, `capabilities/`, `icons/`, `build.rs`, `tests/`. |
| `docs/` | This documentation, as Markdown. |
| `website/` | The Docusaurus site that publishes `docs/` (`docusaurus.config.js`, `sidebars.js`). |
| `scripts/unquarantine-macos.command` | A double-click script for testers: runs `xattr -cr` on `passbolt-desktops.app` so macOS opens the unsigned build. See [Release builds](../getting-started/release-builds.md). |
| `tauri/` | The Obsidian notes of passbolt-desktop: `Home.md`, `architecture/` (topic system, IPC layer, state, ...), `features/` (login, MFA, logout, ..., `14 - System Tray.md`) and `security/`. Code comments point to them, such as `tauri/features/14 - System Tray.md`. |
| `plans/` | Working notes of past changes (11 files). |
| `public/` | Default Vite images (`tauri.svg`, `vite.svg`). |
| `package.json` | Root scripts: `tauri:dev`, `tauri:dev:debug`, `tauri:dev:trace`, `tauri:dev:release`, `build:all`, `build:webviews`, `account:delete:macos`, and `prepare` (`husky`). |
| `vite.config.js` | Vite dev server on port 1420, used by `beforeDevCommand` of `tauri.conf.json`. |
| `CLAUDE.md` | Notes for AI assistants. Parts of it predate the split of the services and the tray; the code wins. |

There is no `notes/` folder: the feature notes of passbolt-desktop are in `tauri/`.

### Tooling

| Path | Content |
|---|---|
| `.devcontainer/` | A Dev Container on `mcr.microsoft.com/devcontainers/typescript-node:22`, with `@aikidosec/safe-chain` (npm packages younger than 48 hours refused, except `@passbolt/*` and `@aikidosec/*`) and the Claude Code CLI. No Rust toolchain. See [Prerequisites](../getting-started/prerequisites.md#dev-container). |
| `.husky/pre-push` | Runs `npm run lint` in both webview apps and `cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings` before each push. Installed by the `prepare` script of the root `package.json`. |
| `.github/workflows/docs.yml` | Builds the site on each change of `docs/` or `website/` and deploys it to GitHub Pages from `master`. |
| `.github/workflows/sonarqube.yml` | On pushes and pull requests to `tauri`, `tauri-2` and `main`: Jest with coverage in both webview apps, `cargo llvm-cov` for Rust, then a SonarQube scan. |
| `sonar-project.properties` | The SonarQube project: sources in `apps/*/src` and `src-tauri/src`. |
| `.gitlab-ci.yml` | A GitLab pipeline: lint (ESLint, lockfile-lint, clippy), test (Jest and Rust coverage), security (SonarQube, `npm audit`, `cargo audit`, secret detection), and a build of the webview `dist/` folders. The macOS and Windows Tauri builds are disabled (`.build:macos`, `.build:windows`). |
| `.claude/rules/` | Project rules for AI assistants: no single-letter names, no `unwrap` in services and state, `RwLock` through `utils/sync`, no `await` while holding a lock, `thiserror` not `anyhow`, no topic string literals, `Logger` instead of `console`. |
| `.claude/skills/` | Assistant recipes: `add-ipc-topic`, `add-rust-service`, `webview-controller-test`. |
| `.vscode/extensions.json` | Recommended VS Code extensions. |

## The Rust crate

The package is named `passbolt`. `src-tauri/src/lib.rs` makes it a library that `main.rs` and the integration tests import as `passbolt::...`.

```text
src-tauri/
├── Cargo.toml            dependencies, features, release profile
├── build.rs              tauri_build::build()
├── tauri.conf.json       Tauri configuration
├── capabilities/         background-webview.json, rendered-webview.json, tray-popup.json
├── icons/
├── tests/                integration tests: models, security, services, state, utils
└── src/
    ├── main.rs           bootstrap
    ├── lib.rs            define_topics! macro, module list
    ├── config.rs         constants and platform URL helpers
    ├── error.rs          AppError
    ├── plugins/          placeholder, not declared in lib.rs
    ├── state/            AppState and sub-states
    ├── models/           IPC envelope and payload types
    ├── topics/           37 topic modules
    ├── utils/            poison-free locks, URL helper
    └── services/         routing, domain and infrastructure services
```

### `src/` modules

| Module | Content |
|---|---|
| `main.rs` | `main()`, the `debug_ping` command, `determine_initial_mode()`. `setup` starts the tray, registers the IPC listeners and spawns the creation of the three webviews. |
| `lib.rs` | The `define_topics!` macro and `pub mod config, error, state, models, utils, topics, services`. |
| `config.rs` | `PROTOCOL_SCHEME`, `DOMAIN_SUFFIX`, the three webview labels (`RENDERED_WEBVIEW_LABEL`, `BACKGROUND_WEBVIEW_LABEL`, `TRAY_WEBVIEW_LABEL`), the six IPC event names, the native topic constants, `browser_url()`, `browser_origin()`, `ipc_connect_src()`, `isolation_frame_src()`, `to_navigation_url()`. |
| `error.rs` | The `AppError` enum. |
| `plugins/mod.rs` | Empty: `// Plugins will be added here as needed.` |

### `state/`

| File | Type | Role |
|---|---|---|
| `app_state.rs` | `AppState` | Root of the state, managed by Tauri. |
| `app_mode.rs` | `AppMode` | `Import`, `Auth`, `Workspace`, and `Tray` for the popup page. |
| `ipc_state.rs` | `IpcState`, `WebviewOrigin`, `ClaimedResponse` | Request IDs with their origin, pending requests, buffered messages for Rendered and the popup. |
| `navigation_state.rs` | `NavigationState` | Ready flags of the three webviews, mode, trusted domain, UUIDs, MFA and import flags. |
| `auth_state.rs` | `AuthState` | Passphrase relay between auth and workspace. |
| `cookie_state.rs` | `CookieState` | Session cookies of the trusted domain. |
| `credential_cache.rs` | `CredentialCache` | In-memory copy of the keyring entries. |

See [Application state](application-state.md).

### `utils/`

| File | Content |
|---|---|
| `sync.rs` | `Mutex` and `RwLock` wrappers around `std::sync` that recover from a poisoned lock instead of panicking. |
| `url.rs` | `to_webview_url()`: a `passbolt://` URL as `WebviewUrl::CustomProtocol`, or `WebviewUrl::External` in its `https://passbolt.` form on Windows. |

### `models/`

| File | Type |
|---|---|
| `ipc_message.rs` | `IpcMessage`, the wire envelope (`topic`, `status`, `message`, `requestId`, `withMultipleParam`), and `unwrap_ipc_array()`. |
| `messaging.rs` | `AllowedTopics`: the whitelist and the reserved topics. |
| `account_metadata.rs` | `AccountMetadata`, `SecurityToken`. |
| `account_secret.rs` | `AccountSecret` (`user_id`, `user_private_armored_key`), zeroized on drop. |
| `clipboard_request.rs`, `download_request.rs`, `http_fetch_request.rs`, `fetch_response.rs`, `mfa_request.rs`, `rbac_entry.rs` | Payloads of the native topics. |

`app_mode.rs`, `index_context.rs` and `webview_target.rs` are also in the folder but not declared in `models/mod.rs`, so they are not compiled. The types in use are `state::AppMode` and the `IndexContext` and `WebviewTarget` of `local_folder_service.rs`.

### `topics/`

37 modules, one per area (`account_topics.rs`, `resource_topics.rs`, `secret_topics.rs`, ..., `quickaccess_topics.rs`, `remember_me_topics.rs`, `sso_topics.rs`, `tray_topics.rs`). Each declares its constants with `define_topics!`, which generates a struct with `pub const` strings and a `values()` method. The whole list is described in the [IPC section](../ipc/README.md).

### `services/`

`services/mod.rs` groups the services in four families:

| Family | Modules |
|---|---|
| Topic routing | `topics/` (`handlers.rs`, `background_handlers.rs`, `rendered_handlers.rs`, `tray_handlers.rs`), `rendered_topic_service.rs`, `background_topic_service.rs` |
| Domain services | `auth_service.rs`, `account_service.rs`, `settings_service.rs`, `mfa_service.rs`, `rbac_service.rs`, `http_fetch_service.rs`, `cookie_service.rs`, `clipboard_service.rs`, `download_service.rs`, `asset_service.rs` |
| Infrastructure | `webview_service.rs`, `ipc_listener_service.rs`, `protocol_service.rs`, `local_folder_service.rs`, `navigation_service.rs`, `keyring_service.rs`, `tray_service.rs` |
| Platform utilities | `webview_security.rs`, `url_validation.rs`, `debug_service.rs`, `key_validation.rs` |

Each service is documented in the [services section](../services/README.md).

### `tests/`

`tests/models.rs`, `tests/services.rs`, `tests/state.rs`, `tests/security.rs` and `tests/utils.rs` are integration test crates; each includes the files of its folder (`tests/services/protocol_service.rs`, `tests/state/credential_cache.rs`, `tests/utils/sync.rs`, ...). Some services also have unit tests in their own file. Run them all with `cargo test --manifest-path=src-tauri/Cargo.toml`.

## Related

- [Overview](overview.md)
- [Tauri configuration](tauri-configuration.md)
- [Contributing](../contributing/README.md)
