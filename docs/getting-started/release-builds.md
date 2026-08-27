---
title: Release builds
sidebar_position: 7
---

# Release builds

Build an optimized binary and the platform installers with `tauri build`.

## Prerequisites

- The toolchain of [Prerequisites](prerequisites.md) on the platform you target: Tauri builds the
  installers of the OS it runs on. There is no cross-compilation setup in the repository.
- Network access: the build runs `npm install` in both webview apps.

## 1. Build

```bash
npm run tauri -- build
```

Tauri then:

1. Runs `beforeBuildCommand` from `src-tauri/tauri.conf.json`: `npm run build:all`, which installs
   and builds both webview apps (seven bundles, the tray popup's included).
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

- DevTools are disabled on the three webviews (`.devtools(false)`), and not opened at startup.
  The `devtools` feature of `tauri` is on, so only these calls keep them off.
- The `eprintln!` diagnostics (`[PROTO]`, `[LOCK]`, `[HTTP]`, the `diag_log!` macro and the
  helpers of `debug_service.rs`) are compiled out. `[MFA_PERF]` lines still print, and
  `env_logger` still reads `RUST_LOG`.
- The tray popup hides when it loses focus.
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

## Versions and names

The version lives in two places that you bump together: `version` in `src-tauri/tauri.conf.json`
and in `src-tauri/Cargo.toml` (both `0.1.0` today). The webviews have their own versions
(`background-webview` 2.1.0, `rendered-webview` 2.0.1); `AppImport.js` passes the one of
`apps/rendered-webview/package.json` to the UI as `extensionVersion`.

:::caution
Before you ship a build, check these points, which the repository does not cover yet:

- **Signing**: no macOS signing identity or notarization and no Windows certificate is
  configured in `tauri.conf.json`. Unsigned builds trigger Gatekeeper and SmartScreen warnings.
- **Webpack mode**: both `webpack.config.js` set `mode: 'development'`, so the release binary
  embeds unminified bundles with source maps (`inline-source-map` for Rendered,
  `cheap-module-source-map` for Background), and `NODE_ENV` is `development`: the JS `Logger`
  and the `console.*` calls still print.
- **Names**: `productName` (`passbolt-desktops`) and `identifier` (`com.passbolt-desktops.app`)
  are placeholders, and `Cargo.toml` still has the template `authors`.
- **Linux hardening**: `apply_linux_settings` in `webview_security.rs` is a stub.
:::

## Open an unsigned build on macOS

A downloaded unsigned `.app` carries the quarantine flag, and macOS says it "is damaged and can't
be opened". `scripts/unquarantine-macos.command` removes the flag:

1. Put the script in the same folder as `passbolt-desktops.app`.
2. Double-click it in Finder. A Terminal window runs `xattr -cr` on the app.
3. Open the app as usual.

If the app is elsewhere, the script asks you to pick it. `xattr` can fail in a folder protected by
macOS privacy settings (`~/Downloads`, `~/Documents`, `~/Desktop`): move the app to
`/Applications` first, or give Terminal **Full Disk Access**.

## Related

- [Run in development](run-in-development.md): the debug build and its log levels.
- [Security](../security/README.md): what the release build hardens.
- [Contributing](../contributing/README.md): tests to run before a release.
