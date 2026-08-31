---
title: HTTP fetch and cookies
sidebar_position: 6
---

# HTTP fetch and cookies

This page documents how Rust performs every HTTP request of the Background webview (`http_fetch_service`) and keeps the session cookies (`CookieState`, `cookie_service`).

Neither webview talks to the network. The Background CSP has no HTTPS origin in `connect-src`; its fetch polyfill sends each request over IPC on `passbolt.http.fetch`, and Rust makes it with `reqwest`.

## Request path

```mermaid
sequenceDiagram
    participant BG as Background fetch polyfill
    participant H as handle_fetch_from_ipc
    participant F as handle_fetch
    participant C as CookieState
    participant S as Passbolt server
    BG->>H: passbolt.http.fetch, requestId, HttpFetchRequest
    H->>F: spawn async task
    F->>F: classify_origin
    F->>C: to_cookie_header, Trusted only
    F->>S: reqwest request
    S-->>F: status, headers, body
    F->>C: harvest Set-Cookie, Trusted only
    F-->>H: FetchResponse
    H->>BG: IpcMessage::success on requestId
```

`handle_http_fetch` in `src-tauri/src/services/topics/background_handlers.rs` hands the message to `http_fetch_service::handle_fetch_from_ipc`, which:

- ignores a message without `requestId`;
- answers `IpcMessage::error(requestId, "Missing request data")` when `message` is absent, and `"Invalid request data"` when it does not parse as `HttpFetchRequest` (after `unwrap_ipc_array`);
- logs `[HTTP] METHOD URL` at info level;
- clones the trusted domain, the `CookieState` and the shared `reqwest::Client` from `AppState`, then runs `handle_fetch` in `tauri::async_runtime::spawn`;
- always answers with `IpcMessage::success`, even for 403 or 502: the HTTP status is inside the `FetchResponse`.

## http_fetch_service

`src-tauri/src/services/http_fetch_service.rs`.

### handle_fetch

```rust
pub async fn handle_fetch(
    request: &HttpFetchRequest,
    trusted_domain: Option<&str>,
    cookies: &CookieState,
    client: &reqwest::Client,
) -> FetchResponse
```

Steps, in order:

| Step | Outcome on failure |
|---|---|
| `classify_origin(url, trusted_domain)` | `403`, body `Unauthorized domain: URL` |
| Parse `request.method` as `reqwest::Method` | `400`, body `Invalid method: METHOD` |
| Method is `OPTIONS` | Returns `FetchResponse::preflight()` without any network call |
| Add `forwardable_headers(origin, headers)` | none |
| Add `Cookie: session_cookie_header(origin, cookies)` when `Some` | none |
| Attach `body` when present and not empty | none |
| `send().await` | `502`, body `Request failed: ...` |
| `harvest_cookies(origin, Set-Cookie values, cookies)` | none |
| Copy every response header whose value is valid text | none |
| `response.text().await` | `502`, body `Body read error: ...` |

The response body is always read as text. Debug builds also print each request, its header count, its status and the body size with `eprintln!`, and the names of harvested cookies; never a value or a body.

### RequestOrigin and classify_origin

```rust
pub enum RequestOrigin { Trusted, PwnedPasswords }

pub fn classify_origin(url: &str, trusted_domain: Option<&str>) -> Option<RequestOrigin>
```

| URL | Result |
|---|---|
| Same origin as the trusted domain | `Some(Trusted)` |
| Same origin as `https://api.pwnedpasswords.com` (`PWNEDPASSWORDS_URL`) | `Some(PwnedPasswords)`, even with no account |
| Anything else, or any URL when `trusted_domain` is `None` and it is not the pwned passwords API | `None` |

Both checks use `url_validation::is_trusted_origin` (scheme, host and port).

### What each destination gets

| Function | `Trusted` | `PwnedPasswords` |
|---|---|---|
| `session_cookie_header(origin, cookies) -> Option<String>` | `cookies.to_cookie_header()` | `None` |
| `forwardable_headers(origin, headers) -> Vec<(&String, &String)>` | all headers | all except `cookie`, `authorization`, `proxy-authorization`, `x-csrf-token` (case-insensitive, `CREDENTIAL_HEADERS`) |
| `harvest_cookies(origin, set_cookie_values, cookies)` | stores each `name=value` before the first `;` | ignores them |

### The HTTP client and its redirect policy

```rust
pub fn build_http_client() -> reqwest::Client
pub fn is_same_origin(first: &url::Url, second: &url::Url) -> bool
```

`AppState::default()` calls `build_http_client()` once and keeps the client in `state.http_client`, so TLS sessions and connections are reused. The function panics if the client cannot be built: starting with a client that follows any redirect would be worse.

The client uses a custom `reqwest::redirect::Policy`:

- it stops with an error after `MAX_REDIRECTS` (10) redirects;
- it follows a redirect only when `is_same_origin(previous, next)` holds (scheme, host, `port_or_known_default`);
- a redirect to another origin is not followed: the 3xx response is returned to Background as it is.

The origin of a request is checked once, on the URL Background gave. The policy stops an allowed host from bouncing the request, and its cookies, elsewhere.

## CookieState

`src-tauri/src/state/cookie_state.rs` is the in-memory cookie jar, `state.cookies`. It wraps `Arc<RwLock<HashMap<String, String>>>` (the poison-free `RwLock` of `utils/sync.rs`), so a clone shares the same jar (the HTTP task and the MFA task each take one). Every request reads it; only `Set-Cookie`, MFA and logout write it.

| Method | Description |
|---|---|
| `set_cookie(name, value)` | Insert or replace. |
| `get_cookie(name) -> Option<String>` | Read one value. |
| `get_all_cookies() -> Vec<(String, String)>` | All pairs, for injection into a webview. |
| `to_cookie_header() -> Option<String>` | `name=value; name=value`, or `None` when empty. |
| `clear()` | Called by `navigation_service::navigate_both_webviews` whenever it enters `AppMode::Auth` (logout, tray **Lock**, session expiry, reload in auth mode) and by `account_service::save_account`. The server rotates a `passbolt_mfa` cookie on pre-auth responses; echoing a stale one back makes it refuse every request. |

The jar holds names and values only: no domain, path or expiry. It is never written to disk and dies with the process.

## cookie_service

`src-tauri/src/services/cookie_service.rs` moves cookies between `CookieState` and the webviews.

### get_cookie

```rust
pub fn get_cookie(cookies: &CookieState, name: &str) -> Option<String>
```

Triggered by `passbolt.background.get-cookie`. The Background cookie polyfill sends the cookie name (a string, possibly in a one-element array). `handle_get_cookie` answers on `requestId` with `IpcMessage::success` carrying the value, or JSON `null` when absent. Without `requestId` there is no answer.

```json
{ "topic": "<REQUEST_ID>", "status": "SUCCESS", "requestId": "<REQUEST_ID>", "message": "csrf-token-value", "withMultipleParam": false }
```

### inject_cookies_into_webview

```rust
pub fn inject_cookies_into_webview(webview: &WebviewWindow, cookies: &CookieState, domain: &str)
```

Called by `auth_service::require_mfa` before Rendered navigates to the MFA page. Strips `https://` or `http://` from the domain, then sets each cookie with path `/`, `secure`, `http_only` and `SameSite::Lax`. A failure is logged per cookie. It then reads back what the webview holds for `https://DOMAIN/` with `cookies_for_url` and logs the count and the names (`DIAG` lines, info level), never the values.

### extract_cookies_from_webview

```rust
pub fn extract_cookies_from_webview(webview: &WebviewWindow, cookie_state: &CookieState, domain: &str) -> usize
```

Called after MFA by `auth_service::handle_mfa_completed`, in an async task: `cookies_for_url` deadlocks on the Windows main thread. Reads `webview.cookies_for_url(domain)` and stores each name and value. Returns the count, 0 on any error.

## Tests

19 tests in `src-tauri/tests/services/http_fetch_service.rs`, plus 8 in `src-tauri/tests/state/cookie_state.rs` for the jar:

| Group | Tests |
|---|---|
| Classification | `test_classify_trusted_domain`, `test_classify_pwnedpasswords`, `test_classify_pwnedpasswords_without_account`, `test_classify_unknown_host_is_refused`, `test_classify_lookalike_host_is_refused`, `test_classify_without_trusted_domain_is_refused` |
| Cookies and headers | `test_session_cookies_go_to_the_trusted_domain`, `test_session_cookies_never_go_to_pwnedpasswords`, `test_all_headers_are_forwarded_to_the_trusted_domain`, `test_credential_headers_are_not_forwarded_to_pwnedpasswords`, `test_cookies_of_the_trusted_domain_are_stored`, `test_cookies_of_pwnedpasswords_are_ignored` |
| Origins | `test_same_origin_ignores_the_path`, `test_same_origin_treats_the_default_port_as_explicit`, `test_another_host_is_another_origin`, `test_another_scheme_is_another_origin`, `test_another_port_is_another_origin` |
| Redirects | `test_a_redirection_to_another_origin_is_not_followed`, `test_a_redirection_on_the_same_origin_is_followed`: each starts local `TcpListener` servers on `127.0.0.1:0` serving canned responses. |

```bash
cargo test --manifest-path=src-tauri/Cargo.toml http_fetch_service
```

## Related

- [Models](models.md): `HttpFetchRequest` and `FetchResponse`.
- [Validation helpers](validation.md): `is_trusted_origin`.
- [MFA](mfa.md): when cookies are copied into and out of the webview.
- [Webviews](../webviews/README.md): the fetch and cookie polyfills on the JavaScript side.
- [Security](../security/README.md): SSRF and session isolation.
