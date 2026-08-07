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
