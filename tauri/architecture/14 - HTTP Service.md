# HTTP Service

Both webviews have `connect-src` CSP directives that block direct HTTPS calls to the API server. All network traffic is proxied through Rust: Background JS intercepts `fetch()`, sends the request over IPC, Rust executes it with `reqwest`, and returns the response.

Source: `src-tauri/src/services/http_fetch_service.rs`, `apps/background-webview/src/polyfill/fetchPolyfill.js`

---

## Why a proxy

WKWebView (macOS) and WebView2 (Windows) block outbound HTTPS from custom protocol origins (`passbolt://`). Even without that constraint, routing all HTTP through Rust gives a single enforcement point for domain whitelisting, cookie management, and SSRF prevention — independent of browser engine behaviour.

---

## Fetch polyfill

`apps/background-webview/src/polyfill/fetchPolyfill.js` replaces `window.fetch` globally in the Background webview. When the browser extension calls `fetch()`:

1. If the URL is not HTTPS (e.g. `passbolt://`, `data:`, `blob:`), the original `fetch` is called directly — the polyfill only intercepts real network requests.
2. Otherwise, the request is serialised and sent to Rust via IPC:

```javascript
const result = await IPCHandler.request('passbolt.http.fetch', {
    url,
    method,
    headers,   // normalised to plain object
    body,      // string, or null
});
return new Response(result.body, { status: result.status, headers: result.headers });
```

Body normalisation handles all `fetch` input types: `ArrayBuffer`, `FormData`, `Blob`, `Request`, and plain strings.

---
