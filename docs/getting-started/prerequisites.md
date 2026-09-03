---
title: Prerequisites
sidebar_position: 2
---

# Prerequisites

Install the Rust toolchain, Node.js and the native libraries Tauri v2 needs on your operating system.

## What every platform needs

| Tool | Version | Why |
|---|---|---|
| Rust (via `rustup`) | 1.80.0 or later | `src-tauri/Cargo.toml` sets `rust-version = "1.80.0"`. The code uses `std::sync::LazyLock`, stable since 1.80. |
| Cargo | ships with Rust | Builds `src-tauri/` (crate `passbolt`, edition 2021). |
| Node.js and npm | a current LTS | Builds the webviews with webpack 5 and runs Jest 29. No `engines` field or `.nvmrc` pins a version; the Dev Container and the docs workflow use Node 22, the SonarQube workflow Node 20. |
| Git | any | Clone the repository. npm also uses it for one Git dependency, see [Installation](installation.md). |
| Tauri CLI | 2.x | Installed locally by `npm install` (`@tauri-apps/cli` in the root `devDependencies`). You do not need `cargo install tauri-cli`. |

Install Rust with `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then make sure `~/.cargo/bin` is on your `PATH`, for example in `~/.zshrc`:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Check the versions:

```bash
rustc --version
node --version
npm --version
```

## macOS

1. Install the Xcode Command Line Tools: `xcode-select --install`.
2. Nothing else: the webview is the system WKWebView, and the account goes to the macOS Keychain
   through the `apple-native` feature of the `keyring` crate.

macOS asks for your login password the first time the app reads its Keychain entries. Click
**Always Allow** to stop the prompt during development.

:::note
`objc2` and `objc2-web-kit` are compiled on macOS only. `src-tauri/src/services/webview_security.rs`
uses them to turn off swipe navigation, pinch-to-zoom, link preview and the context menu of
`WKWebView`.
:::

## Windows

1. Install the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   with the **Desktop development with C++** workload.
2. Make sure the Microsoft Edge WebView2 runtime is installed. It ships with Windows 10 (recent
   updates) and Windows 11.
3. Use the MSVC Rust toolchain (`rustup default stable-msvc`), the default on Windows.

The account is not stored through the `keyring` crate on Windows.
`src-tauri/src/services/keyring_service.rs` calls the WinRT `PasswordVault`
(`windows` crate, feature `Security_Credentials`) directly, because Win32 `CredWrite` caps a
secret at 2560 bytes and an armored PGP private key is larger.

:::caution
The `account:delete:macos` and `tauri:dev*` scripts of the root `package.json` set environment
variables the POSIX way (`RUST_LOG=... tauri dev`). They do not run as is in `cmd.exe` or
PowerShell. Use Git Bash or WSL, or set `RUST_LOG` yourself and run `npx tauri dev`.
:::

## Linux

Install the Tauri v2 system dependencies. On Debian and Ubuntu:

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
  libdbus-1-dev pkg-config
```

- `libwebkit2gtk-4.1-dev`: WebKitGTK, the webview Tauri uses on Linux.
- `libayatana-appindicator3-dev`: the system tray icon (the `tray-icon` feature of `tauri`).
- `libdbus-1-dev` and `pkg-config`: the `sync-secret-service` feature of `keyring` links
  `libdbus-sys` to talk to the Secret Service over D-Bus.

For Fedora, Arch and other distributions, follow the
[Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/) and add the D-Bus
development package.

### The keyring backend

The account is saved through the freedesktop **Secret Service** API. You need a running provider,
such as GNOME Keyring or KWallet, with an unlocked default collection.

- On a desktop session this is usually already the case.
- In a container, a VM without a desktop or a CI runner there is no Secret Service: saving the
  account fails, so the app boots in import mode on every launch, and the keyring tests of
  `cargo test` fail.

Check that a provider answers:

```bash
secret-tool search --all service com.passbolt.desktop
```

`secret-tool` comes with `libsecret-tools` on Debian and Ubuntu.

:::note
WebKitGTK hardening is not implemented yet: `apply_linux_settings` in
`src-tauri/src/services/webview_security.rs` only logs a debug line. Linux is fine for
development, but macOS is the platform with the most native hardening today.
:::

## Dev Container

`.devcontainer/` defines a container for the JavaScript side, which VS Code and JetBrains IDEs
can open (**Reopen in Container**):

| Item | Value |
|---|---|
| Image | `mcr.microsoft.com/devcontainers/typescript-node:22`, user `node` |
| Workspace | the repository, mounted at `/workspaces/passbolt-desktops` |
| npm guard | `@aikidosec/safe-chain`, whose shims come first on the `PATH`: npm refuses packages published less than 48 hours ago (`minimumPackageAgeHours`), except `@passbolt/*` and `@aikidosec/*` |
| Extras | the Git feature, the Claude Code CLI (updated by `post-start.sh`), your `~/.claude` mounted |
| After creation | `npm install` at the root |

The container has no Rust toolchain, no Tauri system libraries and no Secret Service: use it to
build and test the webviews (`npm run build:webviews`, `npm test` in each app). Run
`tauri dev`, `cargo test` and `cargo clippy` on the host. The `.husky/pre-push` hook calls
`cargo clippy`, so a push from inside the container fails unless you install Rust there.

## Editor

The repository recommends three VS Code extensions in `.vscode/extensions.json`:
`tauri-apps.tauri-vscode`, `rust-lang.rust-analyzer` and `vadimcn.vscode-lldb`. The Dev Container
adds ESLint, Prettier, Jest and Claude Code.

## Next steps

- [Installation](installation.md): clone the repository and install the npm dependencies.
- [Run in development](run-in-development.md): build and start the app.
