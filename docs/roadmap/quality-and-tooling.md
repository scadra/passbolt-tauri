---
title: Quality and tooling
sidebar_position: 7
---

# Quality and tooling

Make every change checked by CI, and remove what the code no longer uses.

**Status: proposed.** Today the only workflow, `.github/workflows/docs.yml`, builds this site. No
CI runs the Rust or JavaScript tests, the linters or the audits.

## Continuous integration

| Item | Idea | Status |
|---|---|---|
| Rust | A workflow with `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` on macOS, Windows and Linux. | Proposed |
| JavaScript | `npm ci`, `npm run lint` and `npm test` in both apps. | Proposed |
| Keyring in CI | Tests that do not need the OS keyring (see [bugs](bugs.md)), or a Secret Service started in the Linux job. | Proposed |
| Supply chain | `cargo deny`, `cargo audit`, `npm audit` and `lockfile-lint`. | Proposed |
| Build | `npm run build:webviews` then `tauri build` on each OS, so a broken bundle fails the pull request. | Proposed |

## Tests

| Item | Idea | Status |
|---|---|---|
| Fix the Jest ignore patterns | Both `transformIgnorePatterns` are written `(.!pkg)` instead of `(?!pkg)`, so Babel transforms all of `node_modules`. | Proposed |
| Stop committing `junit.xml` | `apps/background-webview/junit.xml` and `apps/rendered-webview/junit.xml` are outputs of past runs. Ignore them. | Proposed |
| Contract tests per topic | Recorded fixtures replayed against each handler: they also serve the [migration](migration-phases.md). | Planned |
| A Rust formatting config | There is no `rustfmt.toml` nor `clippy.toml`; the naming rule (no single-letter names) is only written in `.claude/rules/`. | Proposed |
