---
title: Contributing
sidebar_position: 1
---

# Contributing

Change Passbolt Desktop safely: the workflow, the conventions, the tests, the dependencies and
how to write these pages.

The repository holds three projects that you build and test separately: the Rust core in
`src-tauri/`, the hidden worker in `apps/background-webview/` and the visible UI in
`apps/rendered-webview/`, which also builds the tray quick access popup (`index-tray.js`). A change often touches more than one of them: a new IPC topic, for
instance, is a constant in Rust and a listener in a webview.

## Pages

| Page | What you find there |
|---|---|
| [Development workflow](development-workflow.md) | Branches, the edit-build-run loop for each part, adding a topic, the pre-push hook and CI (GitLab, SonarQube). |
| [Conventions](conventions.md) | The project rules of `.claude/rules/` (names, `RwLock`, no `unwrap`, `thiserror`, no literal topics, `Logger`), Rust and JavaScript style, commit messages. |
| [Testing](testing.md) | `cargo test` and the two Jest suites: how to run them and what each test file covers. |
| [Dependencies](dependencies.md) | Every crate of `src-tauri/Cargo.toml` and every npm package of the three `package.json`, with its version and its purpose here, plus the `lockfile-lint` setup. |
| [Troubleshooting](troubleshooting.md) | Build, startup, keyring, IPC and test problems, and how to fix them. |
| [Writing the docs](writing-the-docs.md) | The style of these pages, the Docusaurus site in `website/` and its GitHub Pages workflow. |

## Before your first change

1. Set up the toolchain and run the app: [Get started](../getting-started/README.md).
2. Read the [architecture](../architecture/README.md) and the [IPC](../ipc/README.md) sections:
   most bugs come from a message that one webview sends and the other never receives.
3. Read [Security](../security/README.md) if your change touches the CSP, the topic whitelist,
   navigation, the HTTP proxy or the keyring.

## Next steps

- [Development workflow](development-workflow.md): the day-to-day loop.
- [Testing](testing.md): run the suites before you push.
