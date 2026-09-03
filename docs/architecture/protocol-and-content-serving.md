---
title: The passbolt:// protocol
sidebar_position: 6
---

# The passbolt:// protocol

This page explains how the three webviews get their HTML, scripts, styles, fonts and images from the binary through the custom `passbolt://` protocol.

## Why a custom protocol

- **Nothing on disk.** The bundles are embedded in the executable with `rust-embed`, so they cannot be swapped after installation.
- **One origin per webview.** Each webview gets its own host, so the browser engine treats them as unrelated sites.
- **A CSP per page.** The index page is generated on each request with a Content Security Policy that depends on the webview and the mode.

## Origins

Each webview (Rendered, Background, tray popup) has a UUID v4, generated once per run in `NavigationState::default()`. Its origin is built from `config::PROTOCOL_SCHEME` (`passbolt`) and `config::DOMAIN_SUFFIX` (`.passbolt.localhost`):

| Platform | Origin seen by the webview | Built by |
|---|---|---|
| macOS, Linux | `passbolt://UUID.passbolt.localhost/` | `config::browser_origin()` |
| Windows | `https://passbolt.UUID.passbolt.localhost/` | `config::browser_origin()` |

On Windows, WebView2 maps custom schemes to `https://SCHEME.HOST/` when `use_https_scheme(true)` is set, which `webview_service` does on Windows only. Webviews are then created with `WebviewUrl::External` and navigated with URLs rewritten by `config::to_navigation_url()`, which replaces `passbolt://` with `https://passbolt.`. The protocol handler still receives `passbolt://` URLs: Tauri maps them back.

:::note
The suffix is `.passbolt.localhost`, not `.passbolt.local`. Chromium treats only `*.localhost` as a secure context, and the Tauri isolation bridge needs `crypto.subtle`, which only exists in secure contexts. WKWebView treats custom schemes as secure whatever the host.
:::

Page URLs follow one pattern, built by `webview_service::build_webview_url()`:

```text
passbolt://UUID.passbolt.localhost/apps/WEBVIEW/index-MODE.html
```

where `WEBVIEW` is `rendered-webview` or `background-webview` and `MODE` is `import`, `auth` or `workspace`. The tray popup uses its own UUID, the `rendered-webview` folder and the page `index-tray.html` (`AppMode::Tray`).

## Registration

`main.rs` registers the handler with `register_asynchronous_uri_scheme_protocol(config::PROTOCOL_SCHEME, ...)`. The closure gets the `AppState` from the app handle, calls `ProtocolService::handle_request(&url, &state)` and passes the response to the responder. `ProtocolService` holds only `isolation_schema`; it reads the UUIDs and the trusted domain from the state on every request, so a domain set during the import is used by the next page.

## Request routing

`ProtocolService::handle_request()` in `src-tauri/src/services/protocol_service.rs` checks the request, finds the webview, then the file.

```mermaid
flowchart TD
  A["passbolt:// request"] --> B{"raw URL contains '..'?"}
  B -- yes --> X1["403 Path traversal detected"]
  B -- no --> C{"URL parses?"}
  C -- no --> X2["400 Invalid URL"]
  C -- yes --> D{"decoded path contains '..'?"}
  D -- yes --> X1
  D -- no --> E{"host ends with .passbolt.localhost?"}
  E -- no --> X3["403 Invalid domain"]
  E -- yes --> F{"host starts with which UUID?"}
  F -- "Rendered UUID" --> G["target = Rendered"]
  F -- "tray UUID" --> G
  F -- "Background UUID" --> H["target = Background"]
  F -- neither --> X4["404 Unknown webview origin"]
  G --> I["strip apps/WEBVIEW/ prefix"]
  H --> I
  I --> J{"index-import, -auth, -workspace or -tray .html?"}
  J -- yes --> K["generate HTML + CSP header"]
  J -- no --> L{"path prefix"}
  L -- "dist/" --> M["dist assets of the target"]
  L -- "src/, Rendered" --> N["RenderedSrcAssets"]
  L -- "img/, Rendered" --> O["RenderedImgAssets"]
  L -- other --> M
```

The tray UUID maps to `WebviewTarget::Rendered`: the popup is served from the Rendered assets, with its own origin. `parse_index_mode()` reads the mode from the file name only, so nothing stops a webview from requesting another mode's page on its own origin.

| Path after `apps/WEBVIEW/` | Rendered and tray popup | Background | Response headers |
|---|---|---|---|
| `index-import.html`, `index-auth.html`, `index-workspace.html`, `index-tray.html` | Generated page | Generated page | `Content-Type: text/html; charset=utf-8`, `Content-Security-Policy`, `Cache-Control: no-cache, no-store, must-revalidate` |
| `dist/...` | `RenderedDistAssets` | `BackgroundDistAssets` | `Content-Type` from the extension, `Cache-Control: public, max-age=31536000, immutable` |
| `src/...` | `RenderedSrcAssets` (for `src/js/Stylesheet.js`) | Falls back to `dist` | Same |
| `img/...` | `RenderedImgAssets` | Falls back to `dist` | Same |
| anything else, such as `fonts/...` | Looked up in `dist` | Looked up in `dist` | Same |

A file that is not found returns `404 Asset not found`. Under `dist`, a path starting with `locales/` is tried a second time with `locales/passbolt-`, because the webpack config copies the locales of `passbolt-styleguide` to `locales/passbolt-LOCALE/common.json`.

### Embedded folders

```rust title="src-tauri/src/services/protocol_service.rs"
#[derive(RustEmbed)]
#[folder = "../apps/rendered-webview/dist"]
pub struct RenderedDistAssets;

#[derive(RustEmbed)]
#[folder = "../apps/rendered-webview/src"]
pub struct RenderedSrcAssets;

#[derive(RustEmbed)]
#[folder = "../apps/rendered-webview/img"]
pub struct RenderedImgAssets;

#[derive(RustEmbed)]
#[folder = "../apps/background-webview/dist"]
pub struct BackgroundDistAssets;
```

The `dist` folders must exist before you compile the crate: run `npm run build:all` once, then `npm run build:webviews` after a change of the webviews.

### MIME types

`mime_type_for_path()` maps the extension: `js` to `application/javascript`, `css` to `text/css`, `html` to `text/html; charset=utf-8`, `json` and `map` to `application/json`, `woff2`, `woff`, `ttf` to `font/*`, `png`, `jpg`, `jpeg`, `svg`, `ico` to their image types, anything else to `application/octet-stream`.

## The generated index page

`local_folder_service::generate_index_html()` builds the page from an `IndexContext` (`target`, `mode`, `uuid`, `trusted_domain`, `isolation_schema`):

```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta http-equiv="Content-Security-Policy" content="CSP" />
    <meta name="instance-uuid" content="UUID" />
    <style>#__tauri_isolation__ { width: 0 !important; height: 0 !important; position: absolute !important; overflow: hidden !important; border: 0 !important; }</style>
    <script id="stylesheet-manager" data-file="ext_app.min.css" src="BASE/src/js/Stylesheet.js"></script>
</head>
<body>
    <script src="BASE/dist/rendered-workspace.js"></script>
</body>
</html>
```

- The CSP is sent twice: as an HTTP header, which applies before any parsing, and as a `meta` tag.
- The `style` rule hides the isolation iframe that Tauri injects.
- Only the Rendered target (Rendered and the tray popup) gets the `stylesheet-manager` script. `Stylesheet.js` reads the theme from `sessionStorage` and adds a `link` to `/apps/rendered-webview/dist/themes/THEME/FILE`, where `FILE` is `ext_authentication.min.css` in import and auth modes, `ext_app.min.css` in workspace mode and `ext_quickaccess.min.css` for the popup. It follows theme changes through `storage` events.
- The bundle is `dist/rendered-MODE.js` (`dist/rendered-tray.js` for the popup) or `dist/background-MODE.js`.

## The Content Security Policy

`generate_csp()` builds one policy per webview and mode. `BASE` is the asset base of the webview, `passbolt://UUID.passbolt.localhost/apps/WEBVIEW/` (with the Windows form on Windows). `IPC` is the result of `config::ipc_connect_src()`: `ipc://localhost/plugin:event|listen`, `ipc://localhost/plugin:event|emit` and `ipc://localhost/plugin:event|unlisten` (or `https://ipc.localhost/...` on Windows).

| Directive | Rendered | Tray popup (`Tray` mode) | Background |
|---|---|---|---|
| `default-src` | `'none'` | `'none'` | `'none'` |
| `base-uri`, `object-src`, `form-action` | `'none'` | `'none'` | `'none'` |
| `frame-src` | the isolation origin, `ISOLATION_SCHEMA://localhost` | same | same |
| `script-src` | `BASE` | `BASE` | `BASE` |
| `style-src` | `'self' 'unsafe-inline' BASEdist/themes/` | same | `'unsafe-inline'` |
| `font-src` | `BASEfonts/` | same | not set |
| `img-src` | import: `BASEimg/`; auth: adds the trusted domain; workspace: adds the trusted domain, `data:` and `blob:` | `BASEimg/ data:` | not set |
| `connect-src` | import: `IPC`; auth and workspace: `IPC` and the webview's own origin | `IPC` and the webview's own origin | `IPC` and the webview's own origin |

No policy lets a webview connect to the Passbolt server. Background reaches the server through `passbolt.http.fetch`, Rendered never does. Why each directive is there is explained in the [security section](../security/README.md).

## Assets over IPC

WKWebView refuses `fetch()` on custom schemes, so the Rendered fetch polyfill cannot read `passbolt://` files such as locale JSON. It sends `passbolt.rendered.asset-fetch` with the path instead. `asset_service::resolve_asset()`:

1. Rejects an empty path, a path with `..`, or one starting with `/`.
2. Looks the path up in `RenderedDistAssets`, then with the `locales/passbolt-` fallback.
3. Returns a `FetchResponse` shaped `{ status, body, encoding, headers }`: text types (`text/*`, `application/json`, `application/javascript`) as UTF-8, other files as base64.

The response goes back as a `SUCCESS` message on the request ID, to the webview that asked (`forward_to_origin`).

## Related

- [Modes](modes.md)
- [Tauri configuration](tauri-configuration.md)
- [Security](../security/README.md)
- [Webviews](../webviews/README.md)
