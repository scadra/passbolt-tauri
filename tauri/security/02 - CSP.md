# Content Security Policy

CSP is the primary boundary between each webview and the rest of the system. Every page load gets a policy tailored to its webview (Rendered or Background) and its mode (Import, Auth, Workspace). There is no shared or default policy in use at runtime.

## Where CSP comes from

There are two places where CSP is configured in this project:

### 1. tauri.conf.json — static fallback

```json
"app": {
  "security": {
    "csp": "default-src 'none'"
  }
}
```

This is not the policy that runs during normal operation — the protocol handler overrides it with a dynamic CSP on every page load. Its purpose is to be a last-resort safety net.

The threat it protects against: if the protocol handler fails to respond (crash, early startup race, unhandled URL path), Tauri's built-in CSP would apply instead. Without this line, Tauri defaults to no CSP at all, meaning a blank page or error state would load with no content restrictions. With `default-src 'none'`, even a page served outside of the normal flow cannot load scripts, styles, images, or make network connections.

It exists because security must not depend on a single code path being reachable. The dynamic CSP is the primary control; this is the floor below it.

**Important**: this CSP is not dynamic. It is compiled into the binary at build time via `tauri-build` and cannot be changed at runtime. Any modification requires a full rebuild and repackage of the application.

### 2. Protocol handler — dynamic CSP per (webview × mode)

File: `src-tauri/src/services/local_folder_service.rs`

`generate_csp(ctx: &IndexContext)` is called by the protocol handler for every `index-*.html` request. It dispatches to `generate_rendered_csp()` or `generate_background_csp()` depending on the webview.

The resulting CSP string is applied **twice** on every page load:

```rust
Response::builder()
    .header("Content-Security-Policy", &csp)   // HTTP header — enforced before DOM parsing
    .body(html)                                  // HTML body contains <meta http-equiv="CSP"> too
```

The HTTP header is authoritative and takes effect before any HTML is parsed, closing the timing window that the `<meta>` tag alone would leave open.

## Platform URL differences

The exact values of CSP directives depend on the platform because WebView2 on Windows maps the `passbolt://` scheme to HTTPS.

| | macOS (WKWebView) | Windows (WebView2) |
|---|---|---|
| Asset origin | `passbolt://{uuid}.passbolt.localhost/` | `https://passbolt.{uuid}.passbolt.localhost/` |
| IPC connect-src | `ipc://localhost/plugin:event\|*` | `https://ipc.localhost/plugin:event\|*` |
| Isolation frame-src | `{schema}://localhost` | `https://{schema}.localhost` |

Windows requires `*.localhost` because Chromium only treats `*.localhost` as a secure context, which is required for `crypto.subtle` (used by the isolation bridge).

Source: `src-tauri/src/config.rs` — `browser_url()`, `ipc_connect_src()`, `isolation_frame_src()`

---

## Rendered WebView CSP

Source: `generate_rendered_csp()` — `local_folder_service.rs:120-164`

### Directives common to all modes

```
default-src 'none'
base-uri 'none'
object-src 'none'
form-action 'none'
worker-src 'none'
media-src 'none'
frame-ancestors 'none'
frame-src {isolation-schema}://localhost
script-src passbolt://{uuid}.passbolt.localhost/apps/rendered-webview/
style-src 'self' 'unsafe-inline' passbolt://{uuid}.passbolt.localhost/apps/rendered-webview/dist/themes/
font-src passbolt://{uuid}.passbolt.localhost/apps/rendered-webview/fonts/
```

`'unsafe-inline'` in `style-src` is intentional: the browser extension injects inline styles. The `'self'` token covers the dynamically loaded CSS theme (served by the protocol handler).

### Mode-specific directives

#### Import

```
img-src passbolt://{uuid}.passbolt.localhost/apps/rendered-webview/img/
connect-src ipc://localhost/plugin:event|listen
            ipc://localhost/plugin:event|emit
            ipc://localhost/plugin:event|unlisten
```

No API domain in `img-src` — the import flow loads no remote assets. No webview origin in `connect-src` — the import mode does not proxy API calls.

#### Auth

```
img-src passbolt://{uuid}.passbolt.localhost/apps/rendered-webview/img/
        {trusted_domain}/
connect-src ipc://localhost/plugin:event|listen
            ipc://localhost/plugin:event|emit
            ipc://localhost/plugin:event|unlisten
            passbolt://{uuid}.passbolt.localhost/
```

`{trusted_domain}` is the API server domain (e.g. `https://cloud.passbolt.com/`), set during account setup. It is added to `img-src` so the server's logo/avatar can load. The webview's own origin is added to `connect-src` to enable API proxying via Rust IPC.

#### Workspace

```
img-src passbolt://{uuid}.passbolt.localhost/apps/rendered-webview/img/
        {trusted_domain}/
        data:
        blob:
connect-src ipc://localhost/plugin:event|listen
            ipc://localhost/plugin:event|emit
            ipc://localhost/plugin:event|unlisten
            passbolt://{uuid}.passbolt.localhost/
```

`data:` and `blob:` are added to `img-src` for dynamically generated images (avatars, initials).

### Key constraint

`connect-src` **never includes an HTTPS API domain** in any Rendered mode. The Rendered webview cannot make direct HTTP requests to the server — all network calls go through Rust via IPC.

---

## Background WebView CSP

Source: `generate_background_csp()` — `local_folder_service.rs:172-198`

### Directives — identical for all modes

```
default-src 'none'
base-uri 'none'
object-src 'none'
form-action 'none'
worker-src 'none'
media-src 'none'
frame-ancestors 'none'
frame-src {isolation-schema}://localhost
script-src passbolt://{uuid}.passbolt.localhost/apps/background-webview/
style-src 'unsafe-inline'
connect-src ipc://localhost/plugin:event|listen
            ipc://localhost/plugin:event|emit
            ipc://localhost/plugin:event|unlisten
            passbolt://{uuid}.passbolt.localhost/
```

No `img-src`, `font-src`, or `media-src` — the Background webview has no visible UI and loads no visual resources.

`style-src 'unsafe-inline'` without `'self'`: the browser extension injects inline styles internally. There are no external stylesheets to load, so `'self'` would add no value.

`connect-src` includes the webview's own origin (for IPC) but **no HTTPS API domain**. All HTTP requests are proxied through Rust.

The Background CSP does not vary by mode — Import, Auth, and Workspace all get the same policy.

---

## CSP matrix

| Directive | Rendered × Import | Rendered × Auth | Rendered × Workspace | Background × All |
|---|---|---|---|---|
| `default-src` | `'none'` | `'none'` | `'none'` | `'none'` |
| `base-uri` | `'none'` | `'none'` | `'none'` | `'none'` |
| `object-src` | `'none'` | `'none'` | `'none'` | `'none'` |
| `form-action` | `'none'` | `'none'` | `'none'` | `'none'` |
| `worker-src` | `'none'` | `'none'` | `'none'` | `'none'` |
| `media-src` | `'none'` | `'none'` | `'none'` | `'none'` |
| `frame-ancestors` | `'none'` | `'none'` | `'none'` | `'none'` |
| `frame-src` | isolation origin | isolation origin | isolation origin | isolation origin |
| `script-src` | rendered origin | rendered origin | rendered origin | background origin |
| `style-src` | `'self' 'unsafe-inline'` + themes/ | same | same | `'unsafe-inline'` |
| `font-src` | rendered fonts/ | same | same | — |
| `img-src` | rendered img/ | + trusted domain | + `data:` `blob:` | — |
| `connect-src` | IPC only | IPC + self origin | IPC + self origin | IPC + self origin |

---

## Capabilities (Tauri permission layer)

Separate from CSP, Tauri's capability system controls which Tauri APIs each webview can call. Defined in `src-tauri/capabilities/`.

### rendered-webview.json

Applied to windows: `main`, `rendered-webview`

```json
"permissions": [
    "opener:default",
    "core:default",
    "core:event:allow-listen",
    "core:event:allow-emit",
    "opener:allow-open-url"  // restricted to specific URLs
]
```

URL whitelist for `opener:allow-open-url`:
- `https://help.passbolt.com/*`
- `https://www.passbolt.com/*`
- `https://en.wikipedia.org/wiki/Phishing`

### background-webview.json

Applied to window: `background-webview`

```json
"permissions": [
    "core:default",
    "core:event:allow-listen",
    "core:event:allow-emit"
]
```

No `opener` permission — the Background webview cannot open external URLs.

---

## Isolation hook (pre-CSP enforcement)

Before the CSP even evaluates a request, the isolation iframe intercepts every Tauri command. Only four commands pass through:

```javascript
const allowedCommands = new Set([
    'plugin:event|emit',
    'plugin:event|listen',
    'plugin:event|unlisten',
    'plugin:opener|open_url',
]);
```

Any other Tauri API (`plugin:fs`, `plugin:http`, `plugin:shell`, `tauri::invoke`, ...) is blocked by returning `null` from the hook. This is a defense-in-depth layer that runs before Rust, before CSP, and before capabilities.

See [[01- Isolation Pattern]] for the full hook logic.
