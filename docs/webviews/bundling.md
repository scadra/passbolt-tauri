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

Both configs use `mode: 'development'` and one entry per page. The output file is named after the entry.

| App | Entry | Output |
|---|---|---|
| Background | `./index-import.js` | `apps/background-webview/dist/background-import.js` |
| Background | `./index-auth.js` | `apps/background-webview/dist/background-auth.js` |
| Background | `./index-workspace.js` | `apps/background-webview/dist/background-workspace.js` |
| Rendered | `./index-import.js` | `apps/rendered-webview/dist/rendered-import.js` |
| Rendered | `./index-auth.js` | `apps/rendered-webview/dist/rendered-auth.js` |
| Rendered | `./index-workspace.js` | `apps/rendered-webview/dist/rendered-workspace.js` |
| Rendered | `./index-tray.js` | `apps/rendered-webview/dist/rendered-tray.js`, the tray popup |

No `optimization.splitChunks` is configured: the extension and the styleguide end up in every bundle of their app. Webpack still emits a separate chunk for a dynamic `import()`: a local Rendered build also holds `vendors-node_modules_cross-fetch_dist_browser-ponyfill_js.js`, loaded on demand from the same `dist/` folder.

Source maps: Background uses `devtool: 'cheap-module-source-map'` (separate `.map` files), Rendered uses `inline-source-map` (inside the bundle). Both are embedded in the binary with the rest of `dist/`.

`mode: 'development'` also makes webpack define `process.env.NODE_ENV` as `development` in every bundle. The `Logger` of each app checks it to go silent in production, so it never does, even in a release binary. Switch the mode, or set `optimization.nodeEnv`, before relying on it.

## Background webpack config

`apps/background-webview/webpack.config.js`:

| Setting | Value | Why |
|---|---|---|
| `resolve.fallback.crypto` | `false` | Node's `crypto` is not bundled; OpenPGP.js uses Web Crypto. |
| `resolve.fallback.buffer` | `buffer/` | `Buffer` for the account kit decoding and the extension. |
| `resolve.fallback.stream` | `stream-browserify` | Node streams for dependencies of the extension. |
| `CopyWebpackPlugin` | `node_modules/passbolt-styleguide/src/locales/LOCALE/*.json` to `dist/locales/passbolt-LOCALE/common.json`. The locale is the name of the parent folder, read with `path.basename(path.dirname(...))`, so the build works with `/` and `\` separators. | The `passbolt-` prefix comes from the Windows app, where a bare locale folder name was read as a locale of the whole app. |
| `ReplaceInFileWebpackPlugin` | In the three bundles, `/locales/{{lng}}/{{ns}}.json` becomes `https://background.dist/Background/dist/locales/passbolt-{{lng}}/{{ns}}.json`, and `/locales/add/{{lng}}/{{ns}}` becomes `https://background.dist/Background/dist/locales/add/passbolt-{{lng}}/{{ns}}` | The i18next load paths of the extension. |

:::note
The `https://background.dist/` host is the virtual host of the Windows (WebView2) app. In this app, an `https://` fetch goes to the fetch polyfill and then to Rust, which only allows the account's domain and the pwned passwords API. Nothing serves `background.dist`.
:::

There is no `module.rules` entry: the Background code is plain modern JavaScript, bundled as is. `.babelrc` (`@babel/preset-env`) is used by Jest only.

## Rendered webpack config

`apps/rendered-webview/webpack.config.js`:

| Setting | Value | Why |
|---|---|---|
| `resolve.alias` | `react`, `react-dom`, `react-router-dom`, `react-i18next` to the app's own `node_modules` | One copy of React for the app and the styleguide. Two copies would break hooks and contexts. |
| `resolve.extensions` | `*`, `.js`, `.jsx` | |
| `babel-loader` rule | `.js` and `.jsx`, preset `@babel/react`, excludes `node_modules` except `passbolt-styleguide` | The styleguide ships JSX source. |
| `@svgr/webpack` rule | `.svg` to React components, SVGO `preset-default` keeping `viewBox`, ids, title and desc, no id prefixing | Icons such as `LogoSVG`. |
| `CopyWebpackPlugin` | Locales as above to `dist/locales/passbolt-LOCALE/common.json`; `passbolt-styleguide/build/css/themes` to `dist/themes`; `passbolt-styleguide/src/fonts` to `dist/fonts` | CSS themes and fonts are served as files, not bundled. |
| `ReplaceInFileWebpackPlugin` | In the four bundles, `/webAccessibleResources/` becomes `/apps/rendered-webview/`, and `/dist/locales/{{lng}}/` becomes `/apps/rendered-webview/dist/locales/passbolt-{{lng}}/`. Both rules are regular expressions with the `g` flag: a string search replaces only the first match, and the tray bundle holds the quick access routes of `ExtQuickAccess`, more than a hundred `/webAccessibleResources/` paths. | Rewrites the extension paths baked into the styleguide. |

The resulting tree:

```text
apps/rendered-webview/dist/
├── rendered-import.js
├── rendered-auth.js
├── rendered-workspace.js
├── rendered-tray.js
├── vendors-node_modules_cross-fetch_dist_browser-ponyfill_js.js
├── locales/passbolt-en-UK/common.json, passbolt-fr-FR/common.json, ...
├── themes/
│   ├── default/          ext_app.min.css, ext_authentication.min.css, ext_quickaccess.min.css, api_*.min.css, ...
│   ├── midgar/
│   ├── solarized_dark/
│   └── solarized_light/
└── fonts/
```

## Embed the files in the binary

`src-tauri/src/services/protocol_service.rs` declares four `rust-embed` structs:

| Struct | Folder | Served under |
|---|---|---|
| `RenderedDistAssets` | `apps/rendered-webview/dist` | `/apps/rendered-webview/dist/...`, and any other Rendered path as a fallback |
| `RenderedSrcAssets` | `apps/rendered-webview/src` | `/apps/rendered-webview/src/...` (for `src/js/Stylesheet.js`) |
| `RenderedImgAssets` | `apps/rendered-webview/img` | `/apps/rendered-webview/img/...` |
| `BackgroundDistAssets` | `apps/background-webview/dist` | `/apps/background-webview/dist/...`, and any other Background path as a fallback |

In a release build, `rust-embed` compiles the files into the executable. In a debug build (the crate does not enable `rust-embed`'s `debug-embed` feature), it reads them from disk when they are requested: a `webpack --watch` rebuild shows up at the next page load, without recompiling Rust.

:::caution
`RenderedSrcAssets` embeds the whole `apps/rendered-webview/src` folder, including the JSX sources and tests, although only `src/js/Stylesheet.js` is meant to be served. The Rendered CSP limits what the page can load, but the files are in the binary.
:::

## Serve a request

`ProtocolService::handle_request` handles every `passbolt://` URL:

1. Refuses any URL or decoded path containing `..` (403), and any host not ending in `.passbolt.localhost` (403).
2. Picks the target from the UUID at the start of the host: the Rendered and the tray popup UUIDs both select the Rendered assets, the Background UUID the Background ones. An unknown UUID gets a 404.
3. Strips the `apps/rendered-webview/` or `apps/background-webview/` prefix.
4. `index-import.html`, `index-auth.html`, `index-workspace.html` or `index-tray.html`: generates the page with `local_folder_service::generate_index_html`, sends the CSP as a header too, with `Cache-Control: no-cache, no-store, must-revalidate`.
5. `dist/X`: the file from the webview's `dist` struct. If missing and `X` starts with `locales/`, retries with `locales/passbolt-`.
6. `src/X` and `img/X`: Rendered only.
7. Anything else: looked up in the webview's `dist`. This is how the theme CSS's relative font URLs, which resolve to `/apps/rendered-webview/fonts/...`, find `dist/fonts/...`.

Embedded files get `Cache-Control: public, max-age=31536000, immutable` and a MIME type from `mime_type_for_path`: `js`, `css`, `html`, `json`, `woff2`, `woff`, `ttf`, `png`, `jpg`/`jpeg`, `svg`, `ico`, `map`, otherwise `application/octet-stream`.

### What the CSP lets each page load

The CSP is built per webview and mode in `src-tauri/src/services/local_folder_service.rs`. `BASE` stands for `passbolt://UUID.passbolt.localhost/apps/WEBVIEW/`.

| Directive | Rendered | Tray popup | Background |
|---|---|---|---|
| `default-src`, `object-src`, `base-uri`, `form-action` | `'none'` | `'none'` | `'none'` |
| `script-src` | `BASE` | `BASE` | `BASE` |
| `style-src` | `'self' 'unsafe-inline' BASEdist/themes/` | same | `'unsafe-inline'` |
| `font-src` | `BASEfonts/` | same | not set |
| `img-src` | import: `BASEimg/`; auth: plus the trusted domain; workspace: plus `data:` and `blob:` | `BASEimg/ data:` | not set |
| `connect-src` | import: the three IPC URLs; auth and workspace: plus the page origin | the three IPC URLs and the page origin | the three IPC URLs and the page origin |
| `frame-src` | the isolation iframe origin | same | the isolation iframe origin |

The bundles, the themes and the fonts are placed to fit these rules: scripts only from `BASE`, styles only from `dist/themes/`, fonts only from `fonts/`. A change of output paths in webpack must follow the CSP, or the reverse. The rules are explained in [Security](../security/README.md).

## The root Vite setup

The repository root still has the files of the Tauri project template: `vite.config.js`, `@vitejs/plugin-react`, `react@^18.3.1` in the root `package.json`, and `"beforeDevCommand": "npm run dev"` with `"devUrl": "http://localhost:1420"` in `tauri.conf.json`. Vite listens on port 1420 (`strictPort: true`), with HMR on 1421 when `TAURI_DEV_HOST` is set, and ignores `src-tauri/`.

None of it reaches the webviews. `webview_service::create_webviews` and `create_tray_popup` build the three windows from `passbolt://` URLs (or their `https://passbolt.` form on Windows), never from `devUrl`, and `frontendDist` (`../apps/rendered-webview/dist`) is not where the pages come from either. The only code from the root `src/` folder that runs is `src/isolation/`, the isolation hook Tauri loads from `app.security.pattern.options.dir`.

## Related

- [Testing](testing.md): Babel and Jest configuration.
- [What runs where](overview.md): how a page loads its bundle.
- [Rendered webview](rendered-webview.md): `Stylesheet.js` and the themes.
- [Security](../security/README.md): CSP, protocol checks and isolation.
