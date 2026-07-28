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
