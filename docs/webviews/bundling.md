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

## Background webpack config

`apps/background-webview/webpack.config.js`:

| Setting | Value | Why |
|---|---|---|
| `resolve.fallback.crypto` | `false` | Node's `crypto` is not bundled; OpenPGP.js uses Web Crypto. |
| `resolve.fallback.buffer` | `buffer/` | `Buffer` for the account kit decoding and the extension. |
| `resolve.fallback.stream` | `stream-browserify` | Node streams for dependencies of the extension. |
| `CopyWebpackPlugin` | `node_modules/passbolt-styleguide/src/locales/LOCALE/*.json` to `dist/locales/passbolt-LOCALE/common.json` | The `passbolt-` prefix comes from the Windows app, where a bare locale folder name was read as a locale of the whole app. |
| `ReplaceInFileWebpackPlugin` | In the three bundles, `/locales/{{lng}}/{{ns}}.json` becomes `https://background.dist/Background/dist/locales/passbolt-{{lng}}/{{ns}}.json`, and `/locales/add/{{lng}}/{{ns}}` becomes `https://background.dist/Background/dist/locales/add/passbolt-{{lng}}/{{ns}}` | The i18next load paths of the extension. |

:::note
The `https://background.dist/` host is the virtual host of the Windows (WebView2) app. In this app, an `https://` fetch goes to the fetch polyfill and then to Rust, which only allows the account's domain and the pwned passwords API. Nothing serves `background.dist`.
:::

There is no `module.rules` entry: the Background code is plain modern JavaScript, bundled as is. `.babelrc` (`@babel/preset-env`) is used by Jest only.
