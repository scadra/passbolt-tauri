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
