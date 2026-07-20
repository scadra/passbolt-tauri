---
title: Bundling and embedding
sidebar_position: 10
---

# Bundling and embedding

This page explains how the two webview apps are built with webpack, what lands in each `dist/` folder, and how Rust embeds and serves those files from the `passbolt://` protocol.

## Build the bundles

Run the scripts of the root `package.json`:

```bash
npm run build:all        # npm install then webpack, in both apps
npm run build:webviews   # webpack only, in both apps
```

Or build one app from its folder:

```bash
cd apps/background-webview && npm run build         # webpack
cd apps/rendered-webview && npm run build-watch     # webpack --watch
```

`src-tauri/tauri.conf.json` runs `npm run build:all` as `beforeBuildCommand`, so `tauri build` always rebuilds the bundles first. The Rust crate cannot compile without them: the `rust-embed` folders must exist.

## Outputs

Both configs use `mode: 'development'` and one entry per mode. The output file is named after the entry.

| App | Entry | Output |
|---|---|---|
| Background | `./index-import.js` | `apps/background-webview/dist/background-import.js` |
| Background | `./index-auth.js` | `apps/background-webview/dist/background-auth.js` |
| Background | `./index-workspace.js` | `apps/background-webview/dist/background-workspace.js` |
| Rendered | `./index-import.js` | `apps/rendered-webview/dist/rendered-import.js` |
| Rendered | `./index-auth.js` | `apps/rendered-webview/dist/rendered-auth.js` |
| Rendered | `./index-workspace.js` | `apps/rendered-webview/dist/rendered-workspace.js` |

No `optimization.splitChunks` is configured: the extension and the styleguide end up in every bundle of their app. Webpack still emits a separate chunk for a dynamic `import()`: a local Rendered build also holds `vendors-node_modules_cross-fetch_dist_browser-ponyfill_js.js`, loaded on demand from the same `dist/` folder.

Source maps: Background uses `devtool: 'cheap-module-source-map'` (separate `.map` files), Rendered uses `inline-source-map` (inside the bundle). Both are embedded in the binary with the rest of `dist/`.
