---
title: Network access
sidebar_position: 9
---

# Network access

See which hosts the app can talk to, how Rust proxies every request of the Background webview, and how the session cookies are kept to the Passbolt server.

## One way out

Neither webview can open a network connection itself: both CSPs leave HTTPS out of `connect-src` (see [Content Security Policy](content-security-policy.md)). The Background webview's `fetchPolyfill.js` replaces `window.fetch` and sends every `https://` request to Rust:

```js title="apps/background-webview/src/polyfill/fetchPolyfill.js (excerpt)"
const result = await ipc.request('passbolt.http.fetch', {
  url,
  method,
  headers,
  body,
});
```

Bodies are turned into strings first (`ArrayBuffer`, `Uint8Array`, `FormData`, `URLSearchParams`, `Blob`). `passbolt.http.fetch` is a reserved topic: the Rendered webview cannot send it.

```mermaid
sequenceDiagram
  participant BG as Background
  participant R as Rust handle_http_fetch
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
