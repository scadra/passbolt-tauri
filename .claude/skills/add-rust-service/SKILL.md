---
name: add-rust-service
description: Use when adding a new domain service module under src-tauri/src/services/. Wires AppError, log macros, Arc<RwLock> state via utils/sync, AppState registration, and an integration test — keeping every existing service's structural conventions.
---

# Add a Rust service

## When to use

A new domain capability needs its own module in `src-tauri/src/services/` (e.g. `clipboard_service.rs`, `account_service.rs`). For one-off helpers, prefer extending an existing service.

## Checklist

1. **File** — `src-tauri/src/services/<name>_service.rs`. Add a `pub mod <name>_service;` line in `services/mod.rs` (alphabetical).
2. **Module doc** — `//! <Name> service — one-line summary.` followed by a short paragraph on what the service owns. See `examples/service-skeleton.rs`.
3. **Functions over structs** — most services are free functions taking `&AppHandle` and `&AppState`. Only introduce a struct when the service holds its own state (rare; see `KeyringService`).
4. **Errors** — return `Result<T, AppError>` (rule `thiserror-not-anyhow`). Do not `unwrap`/`expect` (rule `no-unwrap-in-services`).
5. **Logging** — `log::{debug, info, warn, error}` with the `[ServiceName]` prefix on every public entry. No `println!`/`eprintln!`.
6. **Shared state** — if the service needs new persistent state, add a `pub <field>: <Type>` to `src-tauri/src/state/app_state.rs` wrapped in `Arc<utils::sync::RwLock<…>>` (rule `prefer-rwlock`). Initialize in `AppState::new`.
7. **No `.await` under lock** — extract from the guard, drop, then await (rule `no-await-while-holding-lock`).
8. **IPC entry point** — if the service is reachable from a topic, route it from `services/background_topic_service.rs` or `services/rendered_topic_service.rs` and add the topic constant via the `add-ipc-topic` skill.
9. **Test** — `src-tauri/tests/services/<name>.rs` with at least a happy path and one error path. Mirror an existing test (e.g. `tests/services/protocol.rs`).

## Verify

```bash
cargo test --manifest-path=src-tauri/Cargo.toml <name>
cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings
```

Then `npm run tauri:dev:trace` and exercise the flow — confirm `[<ServiceName>]` log lines appear in the expected order.

See `examples/service-skeleton.rs`.
