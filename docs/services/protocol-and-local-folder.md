---
title: Protocol and local folder
sidebar_position: 10
---

# Protocol and local folder

This page summarises `protocol_service` and `local_folder_service`, which serve every page and asset of both webviews from the binary over the `passbolt://` scheme.

The design (per-webview origins, CSP per mode) is explained in [Architecture](../architecture/README.md) and [Security](../security/README.md); this page lists the functions and rules.

## protocol_service

`src-tauri/src/services/protocol_service.rs`.

### Embedded folders

Four `rust-embed` structs, paths relative to `src-tauri/`:

| Struct | Folder | Served to |
|---|---|---|
| `RenderedDistAssets` | `../apps/rendered-webview/dist` | Rendered, and `asset_service` |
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
| Host starts with the Rendered or Background UUID from `NavigationState` | `404 Unknown webview origin` |

Then `handle_webview_request` strips `apps/WEBVIEW_DIR/` and routes:

| Path | Response |
|---|---|
| `index-import.html`, `index-auth.html`, `index-workspace.html` | Generated HTML, `Content-Security-Policy` header, `Cache-Control: no-cache, no-store, must-revalidate` |
| `dist/...` | Embedded dist file, with a `locales/passbolt-` fallback for `locales/...` |
| `src/...` | `RenderedSrcAssets`, Rendered only |
| `img/...` | `RenderedImgAssets`, Rendered only |
| anything else | Tried in the webview's dist folder |

Embedded files get `Cache-Control: public, max-age=31536000, immutable`; a missing file is `404 Asset not found`.

### Other public functions

| Function | Description |
|---|---|
| `handle_protocol_request(url, _mode, trusted_domain, isolation_schema, background_uuid, rendered_uuid)` | The same checks without `AppState`, for the tests. |
| `mime_type_for_path(path) -> &'static str` | Extension to MIME: `js`, `css`, `html`, `json`, `woff2`, `woff`, `ttf`, `png`, `jpg`/`jpeg`, `svg`, `ico`, `map`; else `application/octet-stream`. Also used by `asset_service`. |
