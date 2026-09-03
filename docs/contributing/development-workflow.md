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
- **JavaScript**: debug builds open the DevTools of the three webviews (except on Windows, where `webview_security` turns them off in every build). The **Passbolt Background**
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
   A topic Rust does not know is dropped with `DROP topic not allowed from Rendered or Tray`. The
   tray popup goes through the same whitelist on `tray-ipc-message`.
2. **Native topic?** If Rust itself handles it, add a constant to `src-tauri/src/config.rs`, list
   it in the `native` vector of `AllowedTopics`, add it to `reserved` if Rendered must never send
   it, and route it in `RenderedTopicService::handle` or `BackgroundTopicService::handle`.
3. **Listen in Background.** Register `worker.port.on('passbolt.area.verb', ...)` in an events
   file of `apps/background-webview/src/events/`, or rely on the events of
   `passbolt-browser-extension` already wired in `main-*.js`.
4. **Test it.** Add a case to `src-tauri/tests/models/messaging.rs` or
   `tests/services/rendered_topic.rs`, and a Jest test for the controller.

The `add-ipc-topic` skill in `.claude/skills/` walks through the same steps.

## 5. Check before you push

```bash
cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path=src-tauri/Cargo.toml
(cd apps/background-webview && npm run lint && npm test)
(cd apps/rendered-webview && npm run lint && npm test)
```

### The pre-push hook

`npm install` at the root runs `husky` (the `prepare` script), which installs `.husky/pre-push`. Before every `git push` it runs:

1. `npm run lint` in `apps/background-webview` and in `apps/rendered-webview` (lockfile lint, then ESLint);
2. `mkdir -p` of both `dist` folders, so that `rust-embed` compiles;
3. `cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings`.

A failure stops the push. The hook does not run the tests.

### CI

| Pipeline | File | Runs on | Jobs |
|---|---|---|---|
| GitLab CI | `.gitlab-ci.yml` | Merge requests, pushes to `main` | See below |
| SonarQube Analysis | `.github/workflows/sonarqube.yml` | Pushes and pull requests on `tauri`, `tauri-2`, `main` | JS tests with coverage, Rust tests with `cargo llvm-cov`, then the SonarQube scan |
| Documentation | `.github/workflows/docs.yml` | Changes to `docs/`, `website/` | The Docusaurus build, see [Writing the docs](writing-the-docs.md) |

The GitLab pipeline has four stages, in the `node:20-bookworm` image:

| Stage | Job | Does | Blocking |
|---|---|---|---|
| lint | `lint:background-webview`, `lint:rendered-webview` | `npm ci`, `npm run lint` | Yes |
| lint | `lint:rust` | Installs the WebKitGTK libraries and Rust stable, then `cargo clippy -- -D warnings` | Yes |
| test | `test:background-webview`, `test:rendered-webview` | `npm run test:coverage`; JUnit and Cobertura reports | Yes |
| test | `test:rust` | Starts D-Bus and an unlocked `gnome-keyring-daemon`, writes placeholder bundles in `dist/`, runs `cargo llvm-cov`, converts the LCOV report to SonarQube's generic format (`src-tauri/coverage/sonar-coverage.xml`) | Yes |
| build | `build:webview-dist` | `npm ci && npm run build` in both apps, keeps `dist/` one day | Yes |
| security | `sonarqube` | `sonar-scanner` with `sonar-project.properties`, waits for the quality gate | No (`allow_failure`) |
| security | `audit:js` | `npm audit --audit-level=critical` in both apps | No |
| security | `audit:rust` | `cargo audit` on `src-tauri/Cargo.lock` | No |
| security | `secret-detection` | `gitleaks detect` | No |

The macOS and Windows build jobs (`.build:macos`, `.build:windows`) are disabled: their names start with a dot, because they need self-hosted runners.

`sonar-project.properties` sets the sources (`apps/*/src`, `src-tauri/src`), the tests (`*.test.js`, `src-tauri/tests/**/*.rs`), the LCOV and JUnit reports of both apps and the Rust coverage file. CI needs the `SONAR_TOKEN` and `SONAR_HOST_URL` variables.

## 6. Commit and open a pull request

- One logical change per commit, with a [Conventional Commits](conventions.md) message.
- Commit lockfile changes with the `package.json` change that caused them.
- Do not commit `dist/`, `node_modules/` or `website/build`: `.gitignore` excludes them.
- Open the pull request against `master`. If you changed the docs, the Documentation workflow
  builds the site on the pull request, see [Writing the docs](writing-the-docs.md).

## Next steps

- [Conventions](conventions.md): naming and style rules.
- [Testing](testing.md): what the suites cover.
