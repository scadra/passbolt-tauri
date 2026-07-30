---
title: Conventions
sidebar_position: 3
---

# Conventions

Follow the naming, style and commit rules the codebase already uses, in Rust and in JavaScript.

## Names: no single letters

The project rule `.claude/rules/no-shortcut-variables.md` applies to every contributor, human or
not:

> No single-letter variable names. Use full descriptive names: `path` not `p`, `data` not `d`,
> `file` not `f`, `message` not `m`, `value` not `v`. Applies to match bindings, closures, and
> all parameters in both Rust and JavaScript.

```rust
// No
.map_err(|e| AppError::CredentialError(format!("Keyring write error: {}", e)))

// Yes
.map_err(|error| AppError::CredentialError(format!("Keyring write error: {}", error)))
```

Some older code still has short names (`rv_uuid`, `bg_uuid`, `t if t == ...` match guards, `e`
in a few `Err(e)` arms). Do not copy them; rename them when you touch the lines.

## Rust

There is no `rustfmt.toml` or `clippy.toml`: use the defaults of `cargo fmt` and
`cargo clippy --manifest-path=src-tauri/Cargo.toml`.

### Layout

| Folder | Holds |
|---|---|
| `src-tauri/src/config.rs` | Constants: protocol scheme, `DOMAIN_SUFFIX`, webview labels, IPC event names, native topics, platform URL helpers. |
| `src-tauri/src/topics/` | One `*_topics.rs` per area, each a `define_topics!` block. |
| `src-tauri/src/models/` | Serde structs of the wire and of the keyring (`IpcMessage`, `AccountMetadata`, `AccountSecret`, `AllowedTopics`...). |
| `src-tauri/src/services/` | One service per concern (`auth_service`, `rbac_service`, `keyring_service`, `http_fetch_service`, `webview_security`...). `services/topics/` holds the topic handlers. |
| `src-tauri/src/state/` | `AppState` and its parts (`NavigationState`, `IpcState`, `AuthState`, `CookieState`, `CredentialCache`), each behind its own `Mutex`. |
| `src-tauri/tests/` | Integration tests, in folders that mirror `src/`: `models/`, `services/`, `state/`. |

### Style

- Start each module with a `//!` comment that says what it does and why; document public items
  with `///`.
- Split long files into sections with `// ── Section name ───` comments, as in
  `keyring_service.rs` and `webview_security.rs`.
- Return `Result<_, AppError>` (`src-tauri/src/error.rs`, built with `thiserror`) or a
  `Result<_, String>` at service boundaries, and log the error where you drop it.
- Prefix log lines with the component in brackets: `[Keyring]`, `[AuthService]`,
  `[BackgroundTopic]`, `[RenderedTopic]`, `[HTTP]`.
- Never log a secret or a message body: log the topic, a size or a shape. Commit `3659cfb`
  (`fix(security): keep message contents out of the IPC logs`) removed the last ones.
- Wrap passphrases and private keys in `zeroize` types (`Zeroizing`, `ZeroizeOnDrop`).
- Put platform code in separate `#[cfg(target_os = "...")]` functions, one per OS, rather than
  inline branches.
- Gate diagnostics with `cfg!(debug_assertions)` so that release builds do not print them.
- Explain a security choice where it is made, in the comment above the code: the reviewers read
  the "why".
