---
title: Installation
sidebar_position: 3
---

# Installation

Clone the repository and install the npm dependencies of the root and of both webview apps.

## Prerequisites

- The toolchain of [Prerequisites](prerequisites.md): Rust 1.80+, Node.js and npm, Git, and the
  system libraries of your OS.
- Network access to the npm registry and to `github.com` (one transitive dependency is a Git
  repository, see below).

## 1. Clone the repository

```bash
git clone <REPOSITORY_URL> passbolt-tauri
cd passbolt-tauri
```

You get one repository with three npm projects and one Cargo crate:

```text
passbolt-tauri/
├── package.json              # root: Tauri CLI, Vite, husky, the tauri:dev scripts
├── vite.config.js            # dev server on port 1420 (Tauri template)
├── src/isolation/            # Tauri isolation iframe (index.html, index.js)
├── apps/
│   ├── background-webview/   # hidden worker: passbolt-browser-extension + openpgp
│   │   ├── package.json
│   │   ├── index-import.js   # one webpack entry per mode
│   │   ├── index-auth.js
│   │   ├── index-workspace.js
│   │   └── src/              # controllers, services, polyfills, IPCHandler
│   └── rendered-webview/     # visible UI and tray popup: React 17 + passbolt-styleguide
│       ├── package.json
│       ├── index-*.js        # import, auth, workspace, and tray for the popup
│       ├── fonts/  img/
│       └── src/
├── src-tauri/                # Rust core (crate "passbolt")
│   ├── Cargo.toml  tauri.conf.json  build.rs
│   ├── capabilities/         # background-webview.json, rendered-webview.json, tray-popup.json
│   ├── icons/
│   ├── src/                  # config, services, state, topics, models
│   └── tests/
├── scripts/                  # unquarantine-macos.command
├── tauri/                    # feature and architecture notes of passbolt-desktop
├── .devcontainer/            # Dev Container (Node 22, no Rust)
├── .husky/pre-push           # lint and clippy before a push
├── docs/                     # these pages
└── website/                  # the Docusaurus site that publishes docs/
```

## 2. Know where the Passbolt code comes from

You do **not** need sibling checkouts of `passbolt-browser-extension` or `passbolt-styleguide`.
No `package.json` uses a `file:` or `link:` dependency: both packages come from the npm registry,
pinned by the lockfiles.

| Package | Used by | Version in `package.json` | Locked to |
|---|---|---|---|
| `passbolt-browser-extension` | `apps/background-webview` | `5.11.1` (exact) | `5.11.1` from `registry.npmjs.org` |
| `passbolt-styleguide` | both webview apps | `^5.11.3` | `5.11.3` from `registry.npmjs.org` |
| `openpgp` | `apps/background-webview` | `^6.1.1` | see `apps/background-webview/package-lock.json` |

The webviews import their source files straight from `node_modules`, for example
`passbolt-browser-extension/src/all/background_page/...` and
`passbolt-styleguide/src/react-extension/...`. Webpack also copies files out of
`passbolt-styleguide`: the locales (`src/locales/**`), the CSS themes (`build/css/themes`) and the
fonts (`src/fonts`).

:::note
`passbolt-browser-extension` depends on `secrets-passbolt`, declared as
`github:passbolt/secrets.js#v2.0.1`. The lockfile resolves it to
`git+ssh://git@github.com/passbolt/secrets.js.git#09b5a801...`, so npm needs Git and must be able
to reach GitHub when it installs the background webview.
:::

:::tip
To try a local change of the extension or the styleguide, point the dependency of the webview at
your checkout (for example with `npm link`), rebuild the webview, and revert before you commit.
The project ships no script for that: the committed lockfiles always point at the registry.
:::

## 3. Install the root dependencies

```bash
npm install
```

This installs the Tauri CLI (`@tauri-apps/cli`), `@tauri-apps/api`, `@tauri-apps/plugin-opener`,
Vite, `@vitejs/plugin-react` and `husky`. See the [dependencies](../contributing/README.md) page of
the Contributing section for the role of each one.

The `prepare` script then runs `husky`, which installs the Git hook `.husky/pre-push`. Before
each `git push` it runs:

```bash
cd apps/background-webview && npm run lint
cd ../../apps/rendered-webview && npm run lint
cd ../..
mkdir -p apps/background-webview/dist apps/rendered-webview/dist
cargo clippy --manifest-path=src-tauri/Cargo.toml -- -D warnings
```

A lint error or a clippy warning stops the push. The webviews need their `node_modules` for the
lint, and Rust must be installed for clippy.

## 4. Install and build the webviews

```bash
npm run build:all
```

`build:all` runs, in order:

```bash
cd apps/background-webview && npm install && npm run build
cd ../../apps/rendered-webview && npm install && npm run build
```

Each webview has an `.npmrc` with `ignore-scripts=true`: npm never runs the `install` or
`postinstall` scripts of a dependency, and `git-tag-version=false` keeps `npm version` from
creating a Git tag.

The build writes:

| Folder | Contents |
|---|---|
| `apps/background-webview/dist/` | `background-import.js`, `background-auth.js`, `background-workspace.js`, and `locales/passbolt-LOCALE/common.json` |
| `apps/rendered-webview/dist/` | `rendered-import.js`, `rendered-auth.js`, `rendered-workspace.js`, `rendered-tray.js` (the tray popup), `themes/`, `fonts/`, and `locales/passbolt-LOCALE/common.json` |

:::caution
Build the webviews before any `cargo build`, `cargo test` or `tauri dev`.
`src-tauri/src/services/protocol_service.rs` embeds these folders with `#[derive(RustEmbed)]`
(`../apps/rendered-webview/dist`, `../apps/rendered-webview/src`, `../apps/rendered-webview/img`,
`../apps/background-webview/dist`), and the derive fails to compile when a folder is missing.
:::

## 5. Check the Rust side compiles

```bash
cargo build --manifest-path=src-tauri/Cargo.toml
```

The first build downloads and compiles every crate of `src-tauri/Cargo.lock`, which takes a few
minutes.

## Next steps

- [Run in development](run-in-development.md): start the app with `npm run tauri:dev`.
- [First launch](first-launch.md): import your account kit.
