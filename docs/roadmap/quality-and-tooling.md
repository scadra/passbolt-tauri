---
title: Quality and tooling
sidebar_position: 7
---

# Quality and tooling

Make every change checked by CI, and remove what the code no longer uses.

**Status: in progress.** passbolt-desktop brought a GitLab pipeline, a SonarQube workflow and a
pre-push hook. What they run, and what is still missing, is below.

## Continuous integration

`.gitlab-ci.yml` runs on merge requests and on pushes to `main`, in four stages.

| Stage | Jobs | What they run |
|---|---|---|
| lint | `lint:background-webview`, `lint:rendered-webview`, `lint:rust` | `npm ci` and `npm run lint` (lockfile-lint, then ESLint) in each app; `cargo clippy -- -D warnings` on Linux |
| test | `test:background-webview`, `test:rendered-webview`, `test:rust` | `npm run test:coverage` in each app; `cargo llvm-cov` with `gnome-keyring` started under `dbus-launch` for the keyring tests |
| security | `sonarqube`, `audit:js`, `audit:rust`, `secret-detection` | `sonar-scanner` with the three coverage reports, `npm audit --audit-level=critical`, `cargo audit`, `gitleaks`; all four with `allow_failure: true` |
| build | `build:webview-dist`, `.build:macos`, `.build:windows` | The webview bundles; the macOS (`dmg`, `app`) and Windows (`msi`, `nsis`) builds are hidden jobs, disabled for lack of runners |

`.github/workflows/sonarqube.yml` runs the JavaScript and Rust tests with coverage and SonarQube on
GitHub, for pushes and pull requests on the branches `tauri`, `tauri-2` and `main`.
`.husky/pre-push` runs both lints and `cargo clippy -D warnings` before each push.

| Item | Idea | Status |
|---|---|---|
| Rust lint and tests | `cargo clippy -D warnings` and `cargo test` (through `cargo llvm-cov`) on Linux. | Done |
| JavaScript lint and tests | `npm ci`, `npm run lint` and `npm test` in both apps. | Done |
| Keyring in CI | A Secret Service started in the Linux job. Tests that need no OS keyring at all are still to write (see [bugs](bugs.md)). | Done |
| Run on the real branches | The GitLab `workflow` and the GitHub workflow name `main`, `tauri` and `tauri-2`; the default branch of this repository is `master`. | Proposed |
| `cargo fmt --check` | Not run anywhere; there is no `rustfmt.toml`. | Proposed |
| Rust on macOS and Windows | Clippy and the tests run on Linux only, so `webview_security.rs`'s WebView2 and WKWebView code and the `PasswordVault` keyring are never compiled in CI. | Proposed |
| Blocking audits | Make `audit:js`, `audit:rust` and `secret-detection` fail the pipeline; add `cargo deny`. | Proposed |
| Build | Enable the macOS and Windows build jobs once runners exist, so a broken bundle fails the merge request. | Proposed |
| The docs site | `.github/workflows/docs.yml` builds and publishes this site. | Done |

## Tests

| Item | Idea | Status |
|---|---|---|
| Rust tests | 294 tests, all in `src-tauri/tests/` (no `#[cfg(test)]` module is left in `src/`), from 216 on the old `master`: models, state, services, `utils::sync`, the HTTP proxy, key validation. | Done |
| JavaScript tests | 31 test files, from 22: the IPC handlers with a Tauri mock, the polyfills, `WebviewStorage`, `RenderedWebview`, `AppAuthentication`, several controllers. No test covers `index-tray.js`. | In progress |
| Fix the Jest ignore patterns | Both `transformIgnorePatterns` are written `(.!pkg)` instead of `(?!pkg)`, so Babel transforms all of `node_modules`. | Proposed |
| Stop committing `junit.xml` | `apps/background-webview/junit.xml` and `apps/rendered-webview/junit.xml` are outputs of past runs, still tracked. Ignore them. | Proposed |
| Contract tests per topic | Recorded fixtures replayed against each handler: they also serve the [migration](migration-phases.md). | Planned |
| Tests of the tray | `tray_service.rs` and `tray_handlers.rs` have no Rust test; the window geometry of `position_window_under_tray` can be tested as a pure function. | Proposed |
| Coding rules | Seven rules in `.claude/rules/` (no single-letter names, `RwLock` preferred, no `unwrap` in services, `thiserror`, the `Logger`, no magic topic strings, no `await` while a lock is held), but nothing enforces them besides review. | Proposed |

## Dead code and leftovers

| Item | Where | Status |
|---|---|---|
| The Vite template at the root | `vite.config.js`, the `dev`, `build` and `preview` scripts of the root `package.json`: no window loads it. The root `src/` now holds only `src/isolation/`. | Proposed |
| Unused `AppError` variants | `error.rs` has seven variants; only `CredentialError` and `TrayInit` are used. | Proposed |
| `NavigationState.isolation_schema` | Written at startup, `get_isolation_schema` is never called. | Proposed |
| Unused debug helpers | `debug_service::init_logger`, `is_debug` and `open_devtools` are never called; `main.rs` calls `env_logger::init()` itself. | Proposed |
| A capability for a window that does not exist | `capabilities/rendered-webview.json` lists a `main` window. | Proposed |
| `debug_ping` | The only Tauri command; the isolation hook refuses every `invoke`, so no webview can call it. | Proposed |
| Unused tray topics | `passbolt.tray.show-popup`, `passbolt.tray.lock-session`, in Rust and in `apps/rendered-webview/src/topics/trayTopics.js`. | Proposed |
| `console.log` left in the apps | About twenty calls outside tests, against the `use-logger-not-console` rule. | Proposed |

## Dependencies

| Item | Where | Status |
|---|---|---|
| Declared but never imported | `build`, `run`, `npm`, `formdata-node` and `setimmediate` in the Background webview. | Proposed |
| Imported but not declared | `uuid` (imported by `IPCHandler.js`) in the Background webview: it works only as a transitive dependency. | Proposed |
| Tauri versions out of step | The root lockfile resolves `@tauri-apps/api` to 2.5.0 while the `tauri` crate is 2.10.3; the CLI may refuse the mismatch. | Proposed |
| A stale lockfile-lint option | The Background's `--allowed-urls` value is not a URL. | Proposed |

## Project documents

| Item | Status |
|---|---|
| Update `CLAUDE.md`: three webviews with the tray popup, the `.passbolt.localhost` suffix, 21 native topics and the 37 topic modules, the `state/` folder, no debug credential files, `PasswordVault` on Windows, the `npm run tauri:dev` log level. | Proposed |
| Add `LICENSE`, `CONTRIBUTING.md` and `SECURITY.md` at the root, as in the other Passbolt projects; set `license` and `authors` in `Cargo.toml`. | Proposed |
| Move or archive `plans/` and reconcile the notes in `tauri/` with these docs once the work they describe is merged. | Proposed |

## Related

- [Bugs found in the code](bugs.md)
- [Release and distribution](release-and-distribution.md)
- [Contributing](../contributing/README.md)
