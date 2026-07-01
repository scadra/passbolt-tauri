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
| Node.js and npm | a current LTS | Builds the webviews with webpack 5 and runs Jest 29. No `engines` field or `.nvmrc` pins a version; the docs workflow uses Node 22. |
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
