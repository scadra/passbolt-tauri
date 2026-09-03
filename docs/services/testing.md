---
title: Rust test suite
sidebar_position: 14
---

# Rust test suite

This page explains how the Rust tests are organised, what they cover and how to run all of them or a single one.

## Prerequisites

- A Rust toolchain at least `1.80.0` (`rust-version` in `src-tauri/Cargo.toml`).
- The system libraries of Tauri on Linux (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `libsoup-3.0-dev`, `libjavascriptcoregtk-4.1-dev`, `libssl-dev`, `libdbus-1-dev`): the test binaries link the whole crate.
- The webview bundles. `protocol_service` embeds `apps/rendered-webview/dist`, `src`, `img` and `apps/background-webview/dist` with `rust-embed`; build them once with `npm run build:all` (or `npm run build:webviews` when the dependencies are installed). CI only creates the `dist` folders with one placeholder bundle each.
- For `tests/services/keyring_service.rs`: a working OS keyring (Keychain on macOS, a Secret Service daemon such as GNOME Keyring on Linux, Credential Locker on Windows).

## 1. Run every test

```bash
cargo test --manifest-path=src-tauri/Cargo.toml
```

## 2. Run one test or one group

Cargo filters by substring of the test path.

```bash
cargo test --manifest-path=src-tauri/Cargo.toml request_id_is_consumed_on_first_use
cargo test --manifest-path=src-tauri/Cargo.toml http_fetch_service
cargo test --manifest-path=src-tauri/Cargo.toml --test state
```

`--test NAME` runs one integration test binary: `models`, `security`, `services`, `state` or `utils`.

## 3. Lint

```bash
cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings
```

The pre-push hook and CI use `-D warnings`: a warning fails them.

## How the tests are organised

The crate is a library (`passbolt`, `src-tauri/src/lib.rs`) plus a binary (`main.rs`). Every test is an integration test that imports the library: `use passbolt::state::AppState;`. There is no `#[cfg(test)]` module in `src-tauri/src/`.

Each top-level file in `src-tauri/tests/` is one test binary that declares its sub-modules:

```rust title="src-tauri/tests/services.rs"
mod services {
    mod background_topic;
    mod download_service;
    mod http_fetch_service;
    mod ipc_listener_service;
    mod key_validation;
    mod keyring_service;
    mod local_folder_service;
    mod mfa_service;
    mod navigation_service;
    mod protocol_service;
    mod rendered_topic;
    mod url_validation;
    mod uuid_validation;
    mod webview_service;
}
```

A file that its binary does not declare is not compiled.

| Binary | File | Tests | Covers |
|---|---|---|---|
| `models` | `tests/models/account_metadata.rs` | 11 | `AccountMetadata` serde: required and optional fields, round trip, `textColor` alias |
| | `tests/models/ipc_message.rs` | 6 | `IpcMessage` constructors and serde names |
| | `tests/models/messaging.rs` | 8 | `AllowedTopics` and reserved topics |
| `security` | `tests/security.rs` | 3 | Domain suffix and path traversal strings |
| `services` | `tests/services/background_topic.rs` | 14 | Ready handshake, passphrase relay, login, logout, response forwarding, RBAC interception, import rollback |
| | `tests/services/rendered_topic.rs` | 11 | Topic whitelist, request ID validation and registration, ready drain, RBAC lifecycle |
| | `tests/services/uuid_validation.rs` | 6 | `is_valid_uuid`: v4, nil UUID, random string, empty, truncated, upper case |
| | `tests/services/local_folder_service.rs` | 29 | Index HTML and CSP per webview and mode (import, auth, workspace) |
| | `tests/services/protocol_service.rs` | 14 | `handle_protocol_request` routing and errors, `mime_type_for_path` |
| | `tests/services/webview_service.rs` | 8 | `build_webview_url` |
| | `tests/services/ipc_listener_service.rs` | 7 | `parse_ipc_payload` |
| | `tests/services/keyring_service.rs` | 11 | `KeyringService` against the real OS keyring |
| | `tests/services/mfa_service.rs` | 10 | `is_mfa_url`, `has_mfa_completed`, `build_mfa_url` |
| | `tests/services/navigation_service.rs` | 9 | MFA allowlist state, session expiry path |
| | `tests/services/http_fetch_service.rs` | 19 | `classify_origin`, cookies and credential headers per destination, `is_same_origin`, redirects against local `TcpListener` servers |
| | `tests/services/key_validation.rs` | 22 | OpenPGP armor and packet reading, the rotation check |
| | `tests/services/url_validation.rs` | 11 | `is_trusted_origin` |
| | `tests/services/download_service.rs` | 7 | `sanitize_filename` |
| `state` | `tests/state/app_state.rs` | 14 | `IpcState`, `AuthState`, `NavigationState` lifecycles through `AppState` |
| | `tests/state/ipc_state.rs` | 16 | Request IDs with their origin, pending requests, the Rendered buffer |
| | `tests/state/navigation_state.rs` | 20 | Flags, modes, trusted domain, isolation schema, UUIDs |
| | `tests/state/auth_state.rs` | 6 | The one-shot passphrase |
| | `tests/state/cookie_state.rs` | 8 | The cookie jar |
| | `tests/state/credential_cache.rs` | 18 | `CredentialCache` |
| `utils` | `tests/utils/sync.rs` | 4 | The poison-free `RwLock`: concurrent readers, writer exclusion, poison recovery |

That is 292 `#[test]` functions in 5 binaries.

:::note
`tests/models/account_secret.rs` (2 tests) is not declared in `tests/models.rs`, so it never runs. It expects a redacted `Debug` output that `AccountSecret` does not have.
:::

## Testing approach

- **No `AppHandle`.** Handlers that need a running app (navigation, `emit_to`, cookies in a webview, the tray) are tested through the state they change: the tests build `AppState::new()` and call the same `IpcState`, `NavigationState` and `AuthState` methods the handlers call.
- **Pure functions first.** URL, MFA, CSP, packet parsing and filename logic are pure and tested directly.
- **Real dependencies where cheap.** The keyring tests use `KeyringService::new("com.passbolt.test.NAME")` and clean up with `remove_account`; the redirect tests start `TcpListener` servers on `127.0.0.1:0`.
- **Test names read as sentences**, with a doc comment explaining the security property, for example `rendered_may_not_pass_for_background` or `authentication_error_keeps_an_established_account`.

## Not covered

- `webview_service::create_webviews`, `create_tray_popup`, `webview_security::harden`, the navigation guards themselves, the window events and `ipc_listener_service::register_listeners`: they need a live webview.
- `tray_service`, `tray_handlers`, the tray routing in `RenderedTopicService`, and the `Tray` mode of the CSP.
- `clipboard_service`, `asset_service`, `cookie_service`, `settings_service`, and `rbac_service::inject_desktop_denies` have no direct test.

## Related

- [Commands, errors and config](commands-and-errors.md): `DOMAIN_SUFFIX` and the other constants under test.
- [Application state](state.md): the state the handler tests drive.
- [Testing](../contributing/testing.md): the JavaScript suites and CI.
- [Getting started](../getting-started/README.md): building the webviews before the first build.
