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
