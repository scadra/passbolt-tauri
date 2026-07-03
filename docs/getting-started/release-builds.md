---
title: Release builds
sidebar_position: 7
---

# Release builds

Build an optimized binary and the platform installers with `tauri build`.

## Prerequisites

- The toolchain of [Prerequisites](prerequisites.md) on the platform you target: Tauri builds the
  installers of the OS it runs on. There is no cross-compilation setup in the repository.
- Network access: the build runs `npm install` in both webviews.

## 1. Build

```bash
npm run tauri -- build
```

Tauri then:

1. Runs `beforeBuildCommand` from `src-tauri/tauri.conf.json`: `npm run build:all`, which installs
   and builds both webviews.
2. Compiles `src-tauri/` with the release profile and the default feature `custom-protocol`
   (`tauri/custom-protocol`, marked "DO NOT REMOVE" in `Cargo.toml`).
3. Embeds `apps/rendered-webview/dist`, `apps/rendered-webview/src`, `apps/rendered-webview/img`
   and `apps/background-webview/dist` into the binary through `rust-embed`, plus `frontendDist`
   (`../apps/rendered-webview/dist`) as the Tauri frontend.
4. Builds the bundles listed by `bundle.targets`.

To try the release profile without bundling, run `npm run tauri:dev:release`
(`tauri dev -- --release`).

## The release profile

`src-tauri/Cargo.toml` tunes the release build for size:

```toml title="src-tauri/Cargo.toml"
[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

| Setting | Effect |
|---|---|
| `panic = "abort"` | A panic stops the process instead of unwinding. |
| `codegen-units = 1`, `lto = true` | Whole-program optimization: smaller and faster, slower to compile. |
| `opt-level = "s"` | Optimize for size. |
| `strip = true` | Remove symbols from the binary. |

What changes in a release binary, from `cfg!(debug_assertions)` in the code:

- DevTools are disabled on both webviews (`.devtools(false)`), and not opened at startup.
- The `eprintln!` diagnostics (`[PROTO]`, `[LOCK]`, `[HTTP]`, the `diag_log!` macro) are compiled
  out. `[MFA_PERF]` lines still print.
- `rust-embed` serves the files from the binary, not from disk.

## Bundle configuration

```json title="src-tauri/tauri.conf.json"
{
  "productName": "passbolt-desktops",
  "version": "0.1.0",
  "identifier": "com.passbolt-desktops.app",
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

`"targets": "all"` builds every bundle format Tauri supports on the host:

| Host | Bundles |
|---|---|
| macOS | `.app` and `.dmg` |
| Windows | `.msi` (WiX) and the NSIS `-setup.exe` |
| Linux | `.deb`, `.rpm` and `.AppImage` |

You find them under `src-tauri/target/release/bundle/`, one folder per format. Build one format
only with `npm run tauri -- build --bundles dmg` (or `deb`, `msi`, ...).

## Icons

`bundle.icon` lists five files of `src-tauri/icons/`: the PNGs for Linux, `icon.icns` for macOS
and `icon.ico` for Windows. The folder also holds the Windows Store logos (`Square*Logo.png`,
`StoreLogo.png`) and `android/` and `ios/` sets, which the desktop bundles do not use.

Regenerate the whole set from the 2048 x 2048 `app-icon.png` at the root of the repository:

```bash
npm run tauri -- icon app-icon.png
```
