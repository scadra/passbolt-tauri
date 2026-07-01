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
