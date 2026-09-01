---
title: Protocol and local folder
sidebar_position: 10
---

# Protocol and local folder

This page summarises `protocol_service` and `local_folder_service`, which serve every page and asset of the three webviews from the binary over the `passbolt://` scheme.

The design (per-webview origins, CSP per mode) is explained in [Architecture](../architecture/README.md) and [Security](../security/README.md); this page lists the functions and rules.

## protocol_service

`src-tauri/src/services/protocol_service.rs`.

### Embedded folders

Four `rust-embed` structs, paths relative to `src-tauri/`:

| Struct | Folder | Served to |
|---|---|---|
| `RenderedDistAssets` | `../apps/rendered-webview/dist` | Rendered and the tray popup, and `asset_service` |
| `RenderedSrcAssets` | `../apps/rendered-webview/src` | Rendered, under `src/` |
| `RenderedImgAssets` | `../apps/rendered-webview/img` | Rendered, under `img/` |
| `BackgroundDistAssets` | `../apps/background-webview/dist` | Background |

### ProtocolService

```rust
pub struct ProtocolService { isolation_schema: Option<String> }

impl ProtocolService {
    pub fn new(isolation_schema: Option<String>) -> Self;
    pub fn handle_request(&self, url: &str, state: &AppState) -> Response<Vec<u8>>;
}
```

`main.rs` builds it with the Tauri isolation schema taken from `context.pattern()` and registers it with `register_asynchronous_uri_scheme_protocol("passbolt", ...)`.

`handle_request` checks, in order:

| Check | Response on failure |
|---|---|
| Raw URL contains `..` | `403 Path traversal detected` |
| URL parses | `400 Invalid URL` |
| Parsed path contains `..` (catches `%2e%2e`) | `403 Path traversal detected` |
| Host ends with `.passbolt.localhost` (`config::DOMAIN_SUFFIX`) | `403 Invalid domain` |
| Host starts with the Rendered, tray or Background UUID from `NavigationState`, checked in that order | `404 Unknown webview origin` |

The tray UUID maps to `WebviewTarget::Rendered`: the popup reads the Rendered embeds, from its own origin. The check is `host.starts_with(uuid)`, not an exact host match.

Then `handle_webview_request` strips `apps/WEBVIEW_DIR/` and routes:

| Path | Response |
|---|---|
| `index-import.html`, `index-auth.html`, `index-workspace.html`, `index-tray.html` | Generated HTML, `Content-Security-Policy` header, `Cache-Control: no-cache, no-store, must-revalidate` |
| `dist/...` | Embedded dist file, with a `locales/passbolt-` fallback for `locales/...` |
| `src/...` | `RenderedSrcAssets`, Rendered only |
| `img/...` | `RenderedImgAssets`, Rendered only |
| anything else | Tried in the webview's dist folder |

Embedded files get `Cache-Control: public, max-age=31536000, immutable`; a missing file is `404 Asset not found`.

### Other public functions

| Function | Description |
|---|---|
| `handle_protocol_request(url, _mode, trusted_domain, isolation_schema, background_uuid, rendered_uuid)` | The same checks without `AppState`, for the tests. It knows no tray UUID. |
| `mime_type_for_path(path) -> &'static str` | Extension to MIME: `js`, `css`, `html`, `json`, `woff2`, `woff`, `ttf`, `png`, `jpg`/`jpeg`, `svg`, `ico`, `map`; else `application/octet-stream`. Also used by `asset_service`. |

## local_folder_service

`src-tauri/src/services/local_folder_service.rs` builds the index page and its CSP.

```rust
pub enum WebviewTarget { Rendered, Background }

pub struct IndexContext<'a> {
    pub target: &'a WebviewTarget,
    pub mode: &'a AppMode,
    pub uuid: &'a str,
    pub trusted_domain: Option<&'a str>,
    pub isolation_schema: Option<&'a str>,
}

pub fn generate_index_html(ctx: &IndexContext) -> String;
pub fn generate_csp(ctx: &IndexContext) -> String;
```

The generated page has the CSP in a `meta` tag (and `protocol_service` also sends it as a header), a `meta name="instance-uuid"`, a style that hides the `#__tauri_isolation__` iframe, and the bundle `dist/rendered-MODE.js` or `dist/background-MODE.js`. Rendered also gets `src/js/Stylesheet.js` with `data-file` set to `ext_authentication.min.css` (import, auth), `ext_app.min.css` (workspace) or `ext_quickaccess.min.css` (tray). The page served for any webview is chosen from the path: the handler does not check that the mode matches `NavigationState::current_mode`.

### CSP directives

`BASE` is the browser-visible asset base, `passbolt://UUID.passbolt.localhost/apps/WEBVIEW_DIR/` (on Windows `https://passbolt.UUID.passbolt.localhost/...`). `IPC` is `config::ipc_connect_src()`: the `plugin:event|listen`, `emit` and `unlisten` URLs on `ipc://localhost` (`https://ipc.localhost` on Windows).

| Directive | Rendered | Background |
|---|---|---|
| `default-src`, `base-uri`, `object-src`, `form-action` | `'none'` | `'none'` |
| `frame-src` | isolation iframe, when a schema exists | same |
| `script-src` | `BASE` | `BASE` |
| `style-src` | `'self' 'unsafe-inline' BASEdist/themes/` | `'unsafe-inline'` |
| `font-src` | `BASEfonts/` | not set |
| `img-src` | import: `BASEimg/`; auth: plus the trusted domain; workspace: plus the domain, `data:` and `blob:`; tray: `BASEimg/ data:` | not set |
| `connect-src` | import: `IPC`; auth, workspace and tray: `IPC` plus the webview origin | `IPC` plus the webview origin |

The Passbolt server is never in `connect-src`: all API traffic goes through `passbolt.http.fetch`.

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/services/protocol_service.rs` | 14 tests: index routing for both webviews, dist routing, MIME types, path traversal, unknown UUID, invalid domain, missing file. |
| `src-tauri/tests/services/local_folder_service.rs` | 29 tests: bundle per webview and mode, doctype, charset, `instance-uuid`, isolation `frame-src`, IPC in every `connect-src`, no API domain in `connect-src`, `img-src` per mode, `default-src 'none'`, `form-action 'none'`, `script-src`, `style-src`, `font-src`. |
| `src-tauri/tests/security.rs` | 3 tests on domain suffix and path traversal strings. |

No test covers the `Tray` mode of the CSP or the tray UUID in the protocol handler.

## Related

- [Navigation and webviews](navigation-and-webviews.md): the URLs built for each mode.
- [Clipboard, downloads and assets](clipboard-downloads-assets.md): `asset_service`, which reads the same embedded folder.
- [Architecture](../architecture/README.md): content serving and modes.
- [Security](../security/README.md): the reasoning behind each CSP directive.
