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

## IPC topics

| Topic | Direction | Purpose |
|---|---|---|
| `passbolt.http.fetch` | Background → Rust | Proxy an HTTP request |
| `passbolt.background.get-cookie` | Background → Rust | Read a specific cookie by name |

---

## Request/response structs

**`HttpFetchRequest`** (deserialised from IPC payload):

```rust
pub struct HttpFetchRequest {
    pub url: String,
    pub method: String,                    // defaults to "GET"
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}
```

**`FetchResponse`** (serialised back to JS):

```rust
pub struct FetchResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub encoding: Option<String>,
}
```

---

## Proxy flow

```
Background: fetch("https://demo.passbolt.com/api/v2/resources")
    ↓
fetchPolyfill → IPCHandler.request('passbolt.http.fetch', payload)
    ↓
background-ipc-message → Rust BackgroundTopicService
    ↓
http_fetch_service::handle_fetch_from_ipc()
    ├─ parse HttpFetchRequest
    ├─ domain validation (SSRF check)
    ├─ inject cookies from CookieState → Cookie header
    ├─ reqwest::Client.request(method, url).headers(…).body(…).send().await
    ├─ parse Set-Cookie headers → store in CookieState
    └─ build FetchResponse {status, headers, body}
    ↓
forward_to_background(app, response_ipc)
    ↓
background-ipc-forward {topic: requestId}
    ↓
IPCHandler resolves Promise → fetchPolyfill returns Response
```

The async task is spawned with `tauri::async_runtime::spawn` so the IPC listener thread is never blocked.

---
