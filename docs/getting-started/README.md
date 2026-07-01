---
title: Get started
sidebar_position: 1
---

# Get started

Install the toolchain, build the two webviews and run Passbolt Desktop on your machine.

Passbolt Desktop is a Tauri v2 application: a Rust binary in `src-tauri/` that embeds two webpack
bundles, `apps/background-webview/dist` and `apps/rendered-webview/dist`. You build the bundles
with npm first, then Tauri compiles the Rust core around them.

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
| [Prerequisites](prerequisites.md) | Install Rust, Node.js and the Tauri system libraries for macOS, Windows or Linux, and check the OS keyring backend. |
| [Installation](installation.md) | Clone the repository, understand where the Passbolt packages come from, install the npm dependencies. |
| [Run in development](run-in-development.md) | Build the webviews, start `tauri dev`, pick a log level with `RUST_LOG`. Every npm script explained. |
| [First launch](first-launch.md) | Import an account kit, sign in, reach the workspace, and see what happens under the hood. |
| [Reset the local account](reset-local-account.md) | Remove the account from the macOS Keychain, the Windows PasswordVault or the Linux Secret Service. |
| [Release builds](release-builds.md) | Build the installers with `tauri build`: bundle targets, icons, the release profile. |

## The short version

```bash
git clone <REPOSITORY_URL> passbolt-tauri
cd passbolt-tauri
npm install
npm run build:all
npm run tauri:dev
```

The first launch shows the account kit import screen. Keep a `.passbolt` account kit and its
passphrase at hand.

## Next steps

- [Prerequisites](prerequisites.md): check your toolchain first.
- [Architecture](../architecture/README.md): how the two webviews and the Rust core fit together.
- [Contributing](../contributing/README.md): the workflow, the tests and the conventions.
