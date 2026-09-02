---
title: Conventions
sidebar_position: 3
---

# Conventions

Follow the naming, style, error, locking, logging and commit rules the codebase uses, in Rust and in JavaScript.

## The project rules

`.claude/rules/` holds seven short rules. They apply to every contributor, human or not, and reviewers enforce them.

| Rule file | Rule |
|---|---|
| `no-shortcut-variables.md` | No single-letter names: `path` not `p`, `message` not `m`, `error` not `e`. Applies to match bindings, closures and parameters, in Rust and JavaScript. |
| `prefer-rwlock.md` | Use `RwLock` over `Mutex` in `src-tauri/`, through the poison-free wrappers of `src-tauri/src/utils/sync.rs`, never `std::sync` directly. Keep `Mutex` for write-only fields such as `pending_messages`. Drop a read guard before taking the write guard: there is no upgrade. |
| `no-await-while-holding-lock.md` | Never `.await` while holding a `std::sync` or `utils::sync` guard: the guards are not `Send`, and the webview freezes. Copy what you need, drop the guard, then await. |
| `no-unwrap-in-services.md` | No `.unwrap()` or `.expect()` in `src-tauri/src/services/**` and `src-tauri/src/state/**`: a panic there freezes both webviews. Use `?` with `AppError`, or `let Some(value) = ... else { warn!(...); return };`. Tests and the `main.rs` bootstrap may use `.expect("...")`. |
| `thiserror-not-anyhow.md` | Add error variants to `AppError` in `src-tauri/src/error.rs` with `thiserror`, and a `#[from]` conversion for a new external error type. Do not add `anyhow`. |
| `no-magic-ipc-topics.md` | Never write a `passbolt.*` topic as a string literal. In Rust, declare it in `src-tauri/src/topics/AREA_topics.rs` with `define_topics!` and use `AreaTopics::CONST` (or a `config.rs` constant for a native topic). In JavaScript, import it from the topic registry or `appEventEnumeration.js`. |
| `use-logger-not-console.md` | In `apps/*/src/`, use `Logger` from `shared/Logger.js` instead of `console.*`, with a bracketed area tag first: `Logger.debug("[IPCHandler]", message)`. Test files may keep `console.*`. |

```rust
// No
.map_err(|e| AppError::CredentialError(format!("Keyring write error: {}", e)))

// Yes
.map_err(|error| AppError::CredentialError(format!("Keyring write error: {}", error)))
```

```rust
// No
let guard = state.cookies.lock().unwrap();

// Yes: a poison-free RwLock from utils::sync, read guard dropped at the end of the block
let header = {
    let cookies = self.cookies.read();
    cookies.iter().map(|(name, value)| format!("{}={}", name, value)).collect::<Vec<_>>()
};
```

Older code does not follow every rule yet: short names (`rv_uuid`, `bg_uuid`, `t if t == ...` match guards, `Err(e)` arms), `AuthState` on `std::sync::Mutex` with `.unwrap()`, `.unwrap()` in `is_valid_uuid`, `handlers::navigate_webview` and `protocol_service`, and many `console.*` calls in both apps. Do not copy them; fix them when you touch the lines. The list is in [Known limitations](../security/known-limitations.md).

### Skills for common changes

`.claude/skills/` holds three checklists, usable by hand too:

| Skill | When |
|---|---|
| `add-ipc-topic` | A new topic between Rendered, Background and Rust: the Rust constant, the whitelist, the routing arm, the JavaScript sender and listener, the test. |
| `add-rust-service` | A new module under `src-tauri/src/services/`: `AppError`, log macros, state through `utils/sync`, registration, integration test. |
| `webview-controller-test` | A Jest test for a controller: the IPC port, mocked services, the `SUCCESS` / `ERROR` reply. |

## Rust

There is no `rustfmt.toml` or `clippy.toml`: use the defaults of `cargo fmt` and `cargo clippy`. The pre-push hook and CI run `cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings`.

### Layout

| Folder | Holds |
|---|---|
| `src-tauri/src/config.rs` | Constants: protocol scheme, `DOMAIN_SUFFIX`, the three webview labels, the six IPC event names, native topics, platform URL helpers. |
| `src-tauri/src/topics/` | One `*_topics.rs` per area, each a `define_topics!` block (37 modules). |
| `src-tauri/src/models/` | Serde structs of the wire and of the keyring (`IpcMessage`, `AccountMetadata`, `AccountSecret`, `AllowedTopics`...). |
| `src-tauri/src/services/` | One service per concern (`auth_service`, `tray_service`, `keyring_service`, `http_fetch_service`, `webview_security`...). `services/topics/` holds the topic handlers. |
| `src-tauri/src/state/` | `AppState` and its parts, one module each (`app_state`, `ipc_state`, `navigation_state`, `auth_state`, `cookie_state`, `credential_cache`, `app_mode`). |
| `src-tauri/src/utils/` | `sync.rs` (poison-free `Mutex` and `RwLock`), `url.rs` (`to_webview_url`). |
| `src-tauri/tests/` | Integration tests, in folders that mirror `src/`: `models/`, `services/`, `state/`, `utils/`, plus `security.rs`. A new file must be declared in its binary (`tests/services.rs`...). |

### Style

- Start each module with a `//!` comment that says what it does and why; document public items with `///`. Newer files carry the Passbolt AGPL-3.0 header.
- Split long files into sections with `// ── Section name ───` comments, as in `keyring_service.rs` and `webview_security.rs`.
- Return `Result<_, AppError>` at service boundaries, and log the error where you drop it. Some older services still return `Result<_, String>`.
- Prefix log lines with the component in brackets: `[Keyring]`, `[AuthService]`, `[BackgroundTopic]`, `[RenderedTopic]`, `[TrayService]`, `[HTTP]`.
- Never log a secret or a message body: log the topic, a size or a shape.
- Wrap passphrases and private keys in `zeroize` types (`Zeroizing`, `ZeroizeOnDrop`), and do not derive `Debug` on them.
- Put platform code in separate `#[cfg(target_os = "...")]` functions, one per OS, rather than inline branches.
- Gate diagnostics with `cfg!(debug_assertions)` or the helpers of `debug_service` so that release builds do not print them.
- Explain a security choice where it is made, in the comment above the code: the reviewers read the "why".

## JavaScript

Both webviews share the same ESLint config (`apps/*/.eslintrc.json`, identical files):

- Parser `@babel/eslint-parser` with `@babel/preset-react`, ECMAScript 2018 modules.
- Extends `eslint:recommended` and `plugin:react/recommended`; plugins `jest` and `no-unsanitized`.
- Environments: `browser`, `es6`, `amd`, `webextensions`, `jest`, `node`.

The rules that fail the lint (`error`):

| Rule | Setting |
|---|---|
| `curly` | Braces on every control statement. |
| `no-eval`, `no-implied-eval` | No `eval` or string timers. |
| `no-implicit-coercion`, `no-implicit-globals`, `no-global-assign`, `no-lone-blocks` | On. |
| `no-extend-native` | On, except `Error`. |
| `no-empty` | On, empty `catch` allowed. |
| `strict` | `never`. |
| `prefer-const` | On. |
| `func-names` | `never`: no named function expressions. |
| `object-shorthand` | `consistent`. |
| `multiline-comment-style` | `starred-block`. |
| `one-var` | Initialized variables one per declaration. |
| `no-unsanitized/method`, `no-unsanitized/property` | No unsanitized `innerHTML`, `insertAdjacentHTML`, `document.write`... |

The style rules warn: 2-space indent, semicolons, `1tbs` braces, no space in `{}` (`object-curly-spacing: never`), no space before function parentheses, arrow parentheses only when needed, template literals over concatenation, `no-var`.

Other habits of the JavaScript code:

- Start each file with the Passbolt AGPL-3.0 licence header (`@copyright`, `@license`, `@link`, `@since`).
- Background controllers follow the extension's pattern: a class with `exec()` and `_exec()`, `_exec` answering `SUCCESS` or `ERROR` on the `requestId`.
- Topic strings live in `apps/background-webview/src/enumerations/appEventEnumeration.js` (and `apps/rendered-webview/src/topics/` for the tray) and must match `src-tauri/src/config.rs` or a `topics/*.rs` module.
- Log with `Logger`, and payloads only through `describeMessage`.
- Put tests next to the code: `fooController.js` and `fooController.test.js`.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`.

| Part | Rule | Examples from the history |
|---|---|---|
| `type` | `fix`, `feat`, `refactor` (also `docs`, `test`, `build`, `chore` when they fit) | `fix`, `feat` |
| `scope` | The area changed, lower case | `ipc`, `http`, `auth`, `state`, `keys`, `account`, `settings`, `tray`, `rendered`, `security` |
| summary | Lower case, no final period, says what the change does | `refuse reserved topics coming from Rendered` |

Write a body when the reason is not obvious: what was wrong, what the change does, what it prevents. For example:

```text
fix(ipc): split the listeners into one channel per webview

JS emit() broadcasts to every listener of an event name. With the tray popup
and the main window both on rendered-ipc-message, each request ran twice and
the second sign-in POST got a 409. The popup now uses tray-ipc-message, and
request ids remember which channel they came from.
```

Keep one logical change per commit: the security series of the history adds a feature in one commit (`feat(ipc): track the requests Background sends to Rendered`) and uses it in the next (`fix(ipc): deliver Rendered answers to Background requests`).

## Related

- [Development workflow](development-workflow.md): the checks to run before a pull request.
- [Testing](testing.md): where to put a new test.
- [Logging and secrets hygiene](../security/logging.md): what may be logged.
