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
