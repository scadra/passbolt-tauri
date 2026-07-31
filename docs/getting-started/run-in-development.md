---
title: Run in development
sidebar_position: 4
---

# Run in development

Build the two webviews, start the app with `tauri dev` and choose how much the Rust core logs.

## Prerequisites

- The dependencies installed as in [Installation](installation.md).
- Port `1420` free on `localhost` (see below why).

## 1. Build the webviews

```bash
npm run build:webviews
```

`build:webviews` runs `npm run build` (webpack) in `apps/background-webview`, then in
`apps/rendered-webview`, without `npm install`. Use `npm run build:all` instead the first time or
after a dependency change.

## 2. Start the app

```bash
npm run tauri:dev
```

Tauri then:

1. Runs `beforeDevCommand` from `src-tauri/tauri.conf.json`: `npm run dev`, which starts Vite on
   `http://localhost:1420` (`devUrl`). `vite.config.js` sets `strictPort: true`, so the command
   fails if the port is taken.
2. Compiles `src-tauri/` in debug mode and starts the binary.
3. `main()` in `src-tauri/src/main.rs` calls `env_logger::init()`, registers the `passbolt://`
   protocol, reads the OS keyring in `determine_initial_mode` and picks `import` or `auth`.
4. `webview_service::create_webviews` opens the **Passbolt** window (label `rendered-webview`,
   1024 x 768) and the hidden **Passbolt Background** window (label `background-webview`), each on
   `passbolt://<uuid>.passbolt.localhost/apps/<webview>/index-<mode>.html`.

:::note
`tauri.conf.json` declares no window in `app.windows`, so nothing loads the Vite dev server: both
webviews come from the `passbolt://` protocol. Vite, `@vitejs/plugin-react` and the React 18 of the
root `package.json` are leftovers of the Tauri + React template that Tauri still starts. There is
no hot reload of the webviews.
:::

## 3. Iterate

| You changed | Do this |
|---|---|
| Rust code in `src-tauri/` | Save: `tauri dev` watches `src-tauri/`, recompiles and restarts the app. |
| JavaScript in `apps/*/src` | Run `npm run build:webviews` (or `npm run build-watch` in the app folder), then restart the app. |
| A dependency of a webview | `cd apps/<webview> && npm install`, rebuild, restart. |

In a debug build, `rust-embed` reads the embedded folders from disk at runtime instead of from the
binary, so a webview rebuild does not need a Rust recompilation. A release build embeds the files
at compile time.

Debug builds open the DevTools of both webviews at startup (`open_devtools()` under
`#[cfg(debug_assertions)]` in `webview_service.rs`), and `.devtools(cfg!(debug_assertions))` keeps
them disabled in release builds.

## Choose a log level

`env_logger` reads the `RUST_LOG` variable. The crate is named `passbolt`, so `passbolt=...`
targets the app and leaves the dependencies (Tauri, reqwest, hyper) at the global level.

| Script | Command | What you see |
|---|---|---|
| `tauri:dev` | `RUST_LOG=warn,passbolt=info tauri dev` | App milestones (`Passbolt Desktop starting...`, `Initial mode: Auth`, page loads), warnings of every crate. |
| `tauri:dev:debug` | `RUST_LOG=debug tauri dev` | Every topic routed by `RenderedTopicService` and `BackgroundTopicService`, plus the debug output of all crates. |
| `tauri:dev:trace` | `RUST_LOG=trace tauri dev` | Everything, very verbose. |
| `tauri:dev:release` | `tauri dev -- --release` | The app compiled with the release profile; `RUST_LOG` is not set, so `env_logger` prints errors only. |

You can also write your own filter:

```bash
RUST_LOG=warn,passbolt::services::http_fetch_service=debug npx tauri dev
```

:::caution
Debug builds also write diagnostic lines to stderr with `eprintln!`, whatever `RUST_LOG` says:
`[PROTO]`, `[LOCK]`, `[PL_LOCK]`, `[H_LOCK]`, `[HTTP]`, `[NavigationService]`,
`[on_new_window]`. They are compiled out of release builds (`cfg!(debug_assertions)` or the
`diag_log!` macro of `services/topics/handlers.rs`). The `[MFA_PERF]` lines of
`auth_service.rs` and `background_handlers.rs` are not gated and print in every build.
:::

## All the npm scripts

### Root `package.json`

| Script | Runs |
|---|---|
| `dev` | `vite`: the dev server on port 1420, started by `tauri dev`. |
| `build` | `vite build`. Not used by Tauri. |
| `preview` | `vite preview`. |
| `build:webviews` | `npm run build` in both webviews. |
| `build:all` | `npm install && npm run build` in both webviews. Also the `beforeBuildCommand` of `tauri build`. |
| `tauri` | The Tauri CLI: `npm run tauri -- <COMMAND>`. |
| `tauri:dev` | `RUST_LOG=warn,passbolt=info tauri dev` |
| `tauri:dev:debug` | `RUST_LOG=debug tauri dev` |
| `tauri:dev:trace` | `RUST_LOG=trace tauri dev` |
| `tauri:dev:release` | `tauri dev -- --release` |
| `account:delete:macos` | Deletes the two Keychain entries, see [Reset the local account](reset-local-account.md). |

### `apps/background-webview` and `apps/rendered-webview`

Both webviews have the same scripts.

| Script | Runs |
|---|---|
| `build` | `webpack`: three entries, `index-import.js`, `index-auth.js`, `index-workspace.js`, in `mode: 'development'`. |
| `build-watch` | `webpack --watch`. |
| `test` | `jest`. |
| `test:unit` | `jest --no-cache ./src/` |
| `test:coverage` | `jest --no-cache ./src/ --coverage` (cobertura, lcov, html, text-summary). |
| `lint` | `lint:lockfile` then `lint:eslint`. |
| `lint:lockfile` | `lockfile-lint` on `package-lock.json`. |
| `lint:eslint` | `eslint -c .eslintrc.json --ext js src` |
| `lint:eslint-fix` | The same with `--fix`. |

The webpack configs differ in what they copy and rewrite:

- **Background** (`devtool: 'cheap-module-source-map'`): resolves `crypto` to `false`, `buffer` to
  `buffer/` and `stream` to `stream-browserify`; copies the styleguide locales to
  `dist/locales/passbolt-LOCALE/common.json`; rewrites the locale load paths of the bundles.
- **Rendered** (`devtool: 'inline-source-map'`): Babel with `@babel/react` on its sources and on
  `passbolt-styleguide`; SVGs through `@svgr/webpack`; aliases `react`, `react-dom`,
  `react-router-dom` and `react-i18next` to its own `node_modules` so the styleguide uses React
  17; copies locales, `build/css/themes` to `dist/themes` and `src/fonts` to `dist/fonts`;
  rewrites `/webAccessibleResources/` to `/apps/rendered-webview/`.

## Next steps

- [First launch](first-launch.md): import an account kit and sign in.
- [Reset the local account](reset-local-account.md): start over from the import screen.
