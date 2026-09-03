---
title: Fixes kept on top
sidebar_position: 3
---

# Fixes kept on top

Read, fix by fix, the security work of the old `master` that this branch keeps on top of
passbolt-desktop: what it does, why, where, and what now behaves differently.

passbolt-desktop had the same gap for each of these, so each fix was cherry-picked with its tests.
The **Commit on master** column gives the original commit; the body of the cherry-pick on this
branch says `(cherry picked from commit ...)`. Two fixes were written for this branch only, and
say so.

## HTTP proxy

All in `src-tauri/src/services/http_fetch_service.rs`, tested in
`src-tauri/tests/services/http_fetch_service.rs`.

| Fix | Why | Code | What changes for you | Commit on master |
|---|---|---|---|---|
| Name the two destinations | The Passbolt server and the pwned passwords API are both allowed, but must not be treated alike. | `RequestOrigin` (`Trusted`, `PwnedPasswords`), `classify_origin` | Nothing by itself: the next fixes use it. A URL that is neither is still refused with a 403 built by the proxy. | `60d004a` |
| Session cookies to the Passbolt server only | The cookie jar has no notion of domain: the session cookie and the CSRF token went with every allowed request, the pwned passwords API included. | `session_cookie_header` | Requests to `api.pwnedpasswords.com` carry no `Cookie` header. | `65bbbb5` |
| Credential headers dropped on third-party requests | A caller could set `Cookie`, `Authorization`, `Proxy-Authorization` or `X-CSRF-Token` on a request to a third party. | `CREDENTIAL_HEADERS`, `forwardable_headers` | These four headers are removed, whatever their case, from any request that does not go to the Passbolt server. | `0e1fa7d` |
| Third-party cookies ignored | A `Set-Cookie` from the pwned passwords API went into the jar, then to the Passbolt server as part of its session. | `harvest_cookies` | Only responses of the Passbolt server write to the cookie jar. | `f9acff8` |
| No cookie values or bodies in debug logs | Debug builds printed the first characters of each cookie and of each response body. | `harvest_cookies`, `handle_fetch` | Debug traces show the cookie name (`Cookie harvested: NAME`) and the body size (`(NB)`) only. | `4c422cc` |
| Same-origin redirects only | The destination was checked once, on the URL the caller gave; the default client then followed any redirect. | `same_origin_redirect_policy`, `build_http_client`, `MAX_REDIRECTS` (10); the client lives in `AppState.http_client` | A redirect to another origin is **no longer followed**: the 3xx response goes back to Background as it is. Same-origin redirects are followed up to ten times. The app refuses to start if the client cannot be built. | `5e7f6ac` |
