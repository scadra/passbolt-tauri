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

## JavaScript

Both webviews share the same ESLint config (`apps/*/.eslintrc.json`, identical files):

- Parser `@babel/eslint-parser` with `@babel/preset-react`, ECMAScript 2018 modules.
- Extends `eslint:recommended` and `plugin:react/recommended`; plugins `jest` and
  `no-unsanitized`.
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

The style rules warn: 2-space indent, semicolons, `1tbs` braces, no space in `{}` (`object-curly-spacing: never`),
no space before function parentheses, arrow parentheses only when needed, template literals over
concatenation, `no-var`.

Other habits of the JavaScript code:

- Start each file with the Passbolt AGPL-3.0 licence header (`@copyright`, `@license`, `@link`,
  `@since`).
- Background controllers follow the extension's pattern: a class with `exec()` and `_exec()`,
  `_exec` answering `SUCCESS` or `ERROR` on the `requestId`.
- Topic strings live in `apps/background-webview/src/enumerations/appEventEnumeration.js` and must
  match `src-tauri/src/config.rs` or a `topics/*.rs` module.
- Put tests next to the code: `fooController.js` and `fooController.test.js`.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`.

| Part | Rule | Examples from the history |
|---|---|---|
| `type` | `fix`, `feat`, `refactor` (also `docs`, `test`, `chore` when they fit) | `fix`, `feat` |
| `scope` | The area changed, lower case | `ipc`, `http`, `auth`, `state`, `keys`, `account`, `settings`, `workspace`, `rendered`, `security` |
| summary | Lower case, no final period, says what the change does | `refuse reserved topics coming from Rendered` |

Write a body when the reason is not obvious: what was wrong, what the change does, what it
prevents. For example:

```text
fix(rendered): wait for the account data before mounting the workspace

isReady() returned a promise, always truthy, so the app context mounted without
_passbolt_data and crashed on its config: a blank screen. AppWorkspace now waits for
the account data, and when it is missing says rendered.is-ready at once so that Rust
delivers the storage updates it holds.
```

Keep one logical change per commit: the security series of the history adds a feature in one
commit (`feat(ipc): track the requests Background sends to Rendered`) and uses it in the next
(`fix(ipc): deliver Rendered answers to Background requests`).

## Related

- [Development workflow](development-workflow.md): the checks to run before a pull request.
- [Testing](testing.md): where to put a new test.
