---
title: Get started
sidebar_position: 1
---

# Get started

Install the toolchain, build the webview bundles and run Passbolt Desktop on your machine.

Passbolt Desktop is a Tauri v2 application: a Rust binary in `src-tauri/` that embeds the webpack
output of two npm projects, `apps/background-webview/dist` and `apps/rendered-webview/dist` (the
latter also holds the bundle of the tray popup, `rendered-tray.js`). You build the bundles with
npm first, then Tauri compiles the Rust core around them.

```mermaid
flowchart LR
  A["1. Prerequisites: Rust, Node.js, OS libraries"] --> B["2. Installation: clone, npm install"]
  B --> C["3. Build the webviews: webpack"]
  C --> D["4. npm run tauri:dev"]
  D --> E["5. First launch: import, auth, workspace"]
```

## Pages

| Page | What you do there |
|---|---|
| [Prerequisites](prerequisites.md) | Install Rust, Node.js and the Tauri system libraries for macOS, Windows or Linux, check the OS keyring backend, or use the Dev Container for the JavaScript side. |
| [Installation](installation.md) | Clone the repository, understand where the Passbolt packages come from, install the npm dependencies and the Git hook. |
| [Run in development](run-in-development.md) | Build the webviews, start `tauri dev`, find the window and the tray icon, pick a log level with `RUST_LOG`. Every npm script explained. |
| [First launch](first-launch.md) | Import an account kit, sign in, reach the workspace, use the tray, and see what happens under the hood. |
| [Reset the local account](reset-local-account.md) | Remove the account from the macOS Keychain, the Windows PasswordVault or the Linux Secret Service. |
| [Release builds](release-builds.md) | Build the installers with `tauri build`: bundle targets, icons, the release profile, opening an unsigned build on macOS. |

## The short version

```bash
git clone <REPOSITORY_URL> passbolt-tauri
cd passbolt-tauri
npm install
npm run build:all
npm run tauri:dev
```

The first launch shows the account kit import screen and a Passbolt icon in the system tray.
Keep a `.passbolt` account kit and its passphrase at hand. Closing the window only hides it: use
**Quit** in the tray menu to stop the app.

## Next steps

- [Prerequisites](prerequisites.md): check your toolchain first.
- [Architecture](../architecture/README.md): how the three webviews, the tray and the Rust core fit together.
- [Contributing](../contributing/README.md): the workflow, the tests and the conventions.
