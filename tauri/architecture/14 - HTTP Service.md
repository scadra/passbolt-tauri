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

## Domain whitelist

Before any network call, Rust validates the target URL against two allowed origins:

1. **Trusted domain** — the user's Passbolt server, set from keyring metadata during account import (`NavigationState::set_trusted_domain()`).
2. **`https://api.pwnedpasswords.com`** — hardcoded, used for breach password checks.

Validation uses `url::Url::parse()` and compares `host_str()`, `scheme()`, and `port_or_known_default()` — not string prefix matching. A URL like `https://demo.passbolt.com.attacker.com` does not pass.

Any other target returns HTTP `403 Unauthorized domain` without making a network request.

---

## Cookie management

**`CookieState`** is an in-memory `Arc<RwLock<HashMap<String, String>>>` stored in `AppState`. It is session-only — it is never written to disk and is wiped on logout.

**Outbound**: on every proxied request, `CookieState::to_cookie_header()` builds a `Cookie: name1=val1; name2=val2` header and injects it.

**Inbound**: after each response, Rust parses `Set-Cookie` headers, extracts `name=value` before the first `;`, and calls `CookieState::set_cookie()`.

**Direct reads**: Background JS's `chrome.cookies.get({ name })` polyfill emits `passbolt.background.get-cookie`. Rust reads the value from `CookieState` and returns it — no network call.

**MFA**: before navigating the Rendered webview to the server's MFA page, `cookie_service::inject_cookies_into_webview()` sets the session cookies directly on WKWebView/WebView2. After MFA completes, `extract_cookies_from_webview()` reads the MFA cookie back and stores it in `CookieState` so subsequent proxied requests include it.

**Logout**: `CookieState::clear()` wipes all entries atomically.

---

## reqwest client

The `reqwest::Client` is initialised once at startup and stored in `AppState`. It is cloned (Arc) into each handler — connections and TLS sessions are pooled.

| Property | Value |
|---|---|
| TLS | System certificate store (rustls) |
| Redirects | Default (up to 5) |
| Timeout | None explicitly set |
| Connection pooling | Yes — shared client reuses TCP/TLS |
| User-agent | Default reqwest |

---

## OPTIONS preflight

When the method is `OPTIONS`, Rust returns a synthetic `200` with CORS headers without forwarding the request. This covers CORS preflight requests that the browser extension may issue — the server never sees them.
