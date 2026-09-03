---
title: Network access
sidebar_position: 9
---

# Network access

See which hosts the app can talk to, how Rust proxies every request of the Background webview, and how the session cookies are kept to the Passbolt server.

## One way out

No webview can open a network connection itself: every CSP, the tray popup's included, leaves HTTPS out of `connect-src` (see [Content Security Policy](content-security-policy.md)). The Background webview's `fetchPolyfill.js` replaces `window.fetch` and sends every `https://` request to Rust:

```js title="apps/background-webview/src/polyfill/fetchPolyfill.js (excerpt)"
const result = await ipc.request('passbolt.http.fetch', {
  url,
  method,
  headers,
  body,
});
```

Bodies are turned into strings first (`ArrayBuffer`, `Uint8Array`, `FormData`, `URLSearchParams`, `Blob`). `passbolt.http.fetch` is a reserved topic: Rendered and the tray popup cannot send it on their channels.

```mermaid
sequenceDiagram
  participant BG as Background
  participant R as Rust handle_fetch_from_ipc
  participant H as http_fetch_service
  participant S as Server
  BG->>R: passbolt.http.fetch url, method, headers, body
  R->>H: handle_fetch with trusted_domain, CookieState, client
  H->>H: classify_origin
  alt not allowed
    H-->>BG: 403 Unauthorized domain
  else allowed
    H->>S: request, filtered headers, cookies if Trusted
    S-->>H: response
    H->>H: harvest_cookies if Trusted
    H-->>BG: status, headers, body
  end
```

## Allowed destinations

`http_fetch_service::classify_origin` returns a `RequestOrigin` or `None`:

| Destination | `RequestOrigin` | Condition |
|---|---|---|
| The account's Passbolt server | `Trusted` | `is_trusted_origin(url, trusted_domain)`; requires an account, so never in import mode before the account is saved |
| `https://api.pwnedpasswords.com` | `PwnedPasswords` | `is_trusted_origin(url, PWNEDPASSWORDS_URL)`; allowed with or without an account |
| Anything else | `None` | Answered with a synthetic `403` and `Unauthorized domain: URL` |

### Origin comparison

`url_validation::is_trusted_origin` parses both URLs with the `url` crate and requires the same scheme, the same host and the same port (`port_or_known_default`). It returns `false` if either URL fails to parse. A prefix match would accept `https://passbolt.example.com.attacker.example`; this does not.

| Candidate | Trusted `https://passbolt.example.com` |
|---|---|
| `https://passbolt.example.com/api/users.json` | Allowed |
| `https://passbolt.example.com.attacker.com/api/` | Refused, other host |
| `http://passbolt.example.com/api/` | Refused, other scheme |
| `https://passbolt.example.com:8443/api/` | Refused, other port |
| `not-a-valid-url` | Refused |

## What each destination receives

| Item | `Trusted` | `PwnedPasswords` |
|---|---|---|
| Request headers given by the caller | All | All except `cookie`, `authorization`, `proxy-authorization`, `x-csrf-token` (case-insensitive) |
| `Cookie` header from `CookieState` | Yes, `CookieState::to_cookie_header()` | Never |
| `Set-Cookie` of the response | Stored in `CookieState` | Ignored |

These rules come from commits `65bbbb5` (session cookies to the Passbolt server only), `0e1fa7d` (credential headers dropped on third-party requests) and `f9acff8` (third-party cookies ignored). The last one stops a third party from planting a cookie that would then be sent to the Passbolt server as part of the session.

## Redirects

`build_http_client` builds one `reqwest::Client`, stored in `AppState::http_client` and reused for every request. Its redirect policy follows a redirect only when it stays on the origin that answered, and stops after `MAX_REDIRECTS = 10`:

```rust title="src-tauri/src/services/http_fetch_service.rs (excerpt)"
let stays_on_origin = attempt
    .previous()
    .last()
    .map(|previous| is_same_origin(previous, attempt.url()))
    .unwrap_or(false);
if stays_on_origin { attempt.follow() } else { attempt.stop() }
```

A cross-origin redirect is not followed: the `3xx` response goes back to Background as it is. The destination is checked once, on the URL the caller gave, so following a cross-origin redirect would let an allowed host send the request anywhere (commit `5e7f6ac`). If the client cannot be built, the app panics rather than run with a client that follows any redirect.

## TLS

The client uses `reqwest` 0.12 with its default features (plus `json`), which select the platform's native TLS stack through `native-tls`. The builder sets no certificate options: certificates are validated against the system trust store, there is no `danger_accept_invalid_certs` and no certificate pinning.

## Other details of the proxy

- `OPTIONS` requests are answered locally with `FetchResponse::preflight()` and never sent.
- An invalid method gets a synthetic `400`. A network error gets `502 Request failed`, a body read error `502 Body read error`.
- The response body is read as text.
- `handle_fetch_from_ipc` ignores a request without `requestId`, and answers `Missing request data` or `Invalid request data` for a bad payload.
- The response body has no size limit, and the client sets no request timeout.

## Cookies

`CookieState` (`src-tauri/src/state/cookie_state.rs`) is an in-memory `Arc<RwLock<HashMap<String, String>>>` of `name=value` pairs. It is never written to disk. `navigate_both_webviews` clears it each time both webviews enter auth mode (logout, tray **Lock**, session expiry), and `save_account` clears it after an import.

| Operation | Function | Used for |
|---|---|---|
| Fill from responses | `harvest_cookies` | Every `Trusted` response |
| Read one cookie | `cookie_service::get_cookie` | `passbolt.background.get-cookie`, sent by the Background `cookiePolyfill.js` (the browser extension's `chrome.cookies.get`). Reserved topic. |
| Copy into the Rendered webview | `inject_cookies_into_webview` | Before the MFA page loads, so the server sees the session. Each cookie is set on the trusted host with `path=/`, `Secure`, `HttpOnly`, `SameSite=Lax`. |
| Copy back from the Rendered webview | `extract_cookies_from_webview` | After MFA completes, with `cookies_for_url`, on an async task because it deadlocks on the Windows main thread |

`CookieState` keeps only names and values: domain, path, expiry and flags of the `Set-Cookie` header are dropped. All cookies are sent to the trusted origin on every request.

## Related

- [Navigation and external links](navigation-and-external-links.md)
- [Content Security Policy](content-security-policy.md)
- [Logging and secrets hygiene](logging.md)
- [Services](../services/README.md)
