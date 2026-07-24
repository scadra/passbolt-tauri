---
title: Rust test suite
sidebar_position: 14
---

# Rust test suite

This page explains how the Rust tests are organised, what they cover and how to run all of them or a single one.

## Prerequisites

- A Rust toolchain at least `1.80.0` (`rust-version` in `src-tauri/Cargo.toml`).
- The webview bundles. `protocol_service` embeds `apps/rendered-webview/dist`, `src`, `img` and `apps/background-webview/dist` with `rust-embed`; build them once with `npm run build:all` (or `npm run build:webviews` when the dependencies are installed).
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

`--test NAME` runs one integration test binary: `models`, `security`, `services` or `state`. `--lib` runs only the inline unit tests.

## 3. Lint

```bash
cargo clippy --manifest-path=src-tauri/Cargo.toml
```
