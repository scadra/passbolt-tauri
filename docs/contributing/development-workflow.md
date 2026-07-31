---
title: Development workflow
sidebar_position: 2
---

# Development workflow

Make a change, build what it touches, try it in the app and open a pull request.

## 1. Branch from master

`master` is the main branch. Name your branch after the kind of change, as the existing ones do:
`fix/desktop-unknown-account`, `feat/rust-worker`, `security/d0-hardening`, `docs/github-pages`.

```bash
git switch master
git pull
git switch -c fix/<SHORT-NAME>
```

## 2. Build what you changed

Each part has its own build. Rebuild only what you touched.

| You changed | Build | Then |
|---|---|---|
| `src-tauri/**/*.rs`, `Cargo.toml`, `tauri.conf.json`, `capabilities/*.json` | Nothing: `tauri dev` recompiles on save. | The app restarts. |
| `apps/background-webview/**` | `cd apps/background-webview && npm run build` | Restart the app. |
| `apps/rendered-webview/**` | `cd apps/rendered-webview && npm run build` | Restart the app. |
| `src/isolation/index.js` | Nothing: Tauri embeds the isolation folder at compile time. | Touch a Rust file or restart `tauri dev` so it recompiles. |
| A `package.json` dependency | `npm install` in that folder, then build. | Commit the updated `package-lock.json`. |

Keep `npm run build-watch` running in a webview folder while you work on it: webpack rebuilds on
every save and you only restart the app.

```bash
# terminal 1
cd apps/rendered-webview && npm run build-watch
# terminal 2
npm run tauri:dev:debug
```

## 3. Debug

- **Rust**: pick a `RUST_LOG` level (`npm run tauri:dev:debug`), see the run in development
  page of [Get started](../getting-started/README.md). The `[RenderedTopic]` and
  `[BackgroundTopic]` lines show every topic routed, dropped or refused.
- **JavaScript**: debug builds open the DevTools of both webviews. The **Passbolt Background**
  window is hidden, but its DevTools window opens anyway: that is where the extension code and
  OpenPGP run.
- **Breakpoints in Rust**: the recommended `vadimcn.vscode-lldb` extension debugs the binary in
  `src-tauri/target/debug/`.

## 4. Add or change an IPC topic

A topic travels from one webview to Rust to the other. A new one needs changes on each hop.

```mermaid
flowchart LR
  A["Rendered: port.request topic"] --> B["isolation iframe: event name allowed"]
  B --> C["RenderedTopicService: AllowedTopics whitelist"]
  C --> D["Background: worker.port.on topic"]
  D --> E["reply on the requestId topic"]
```

1. **Declare it in Rust.** Add the constant to the `define_topics!` block of the right module in
   `src-tauri/src/topics/` (for example `theme_topics.rs`):

   ```rust title="src-tauri/src/topics/theme_topics.rs"
   define_topics!(ThemeTopics {
       FIND_ALL => "passbolt.themes.find-all",
       CHANGE => "passbolt.themes.change",
   });
   ```

   For a new module, add `pub mod` to `src-tauri/src/topics/mod.rs` and its `values()` to the
   `all_topic_sets` vector of `AllowedTopics::default()` in `src-tauri/src/models/messaging.rs`.
   A topic Rust does not know is dropped with `Topic not allowed from Rendered, dropping`.
2. **Native topic?** If Rust itself handles it, add a constant to `src-tauri/src/config.rs`, list
   it in the `native` vector of `AllowedTopics`, add it to `reserved` if Rendered must never send
   it, and route it in `RenderedTopicService::handle` or `BackgroundTopicService::handle`.
3. **Listen in Background.** Register `worker.port.on('passbolt.area.verb', ...)` in an events
   file of `apps/background-webview/src/events/`, or rely on the events of
   `passbolt-browser-extension` already wired in `main-*.js`.
4. **Test it.** Add a case to `src-tauri/tests/models/messaging.rs` or
   `tests/services/rendered_topic.rs`, and a Jest test for the controller.

## 5. Check before you push

```bash
cargo clippy --manifest-path=src-tauri/Cargo.toml
cargo test --manifest-path=src-tauri/Cargo.toml
(cd apps/background-webview && npm run lint && npm test)
(cd apps/rendered-webview && npm run lint && npm test)
```

No CI workflow runs these checks yet: `.github/workflows/docs.yml` only builds the documentation.
Run them yourself.

## 6. Commit and open a pull request

- One logical change per commit, with a [Conventional Commits](conventions.md) message.
- Commit lockfile changes with the `package.json` change that caused them.
- Do not commit `dist/`, `node_modules/` or `website/build`: `.gitignore` excludes them.
- Open the pull request against `master`. If you changed the docs, the Documentation workflow
  builds the site on the pull request, see [Writing the docs](writing-the-docs.md).

## Next steps

- [Conventions](conventions.md): naming and style rules.
- [Testing](testing.md): what the suites cover.
