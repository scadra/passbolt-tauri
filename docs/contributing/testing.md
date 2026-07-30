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
