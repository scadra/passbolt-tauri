//! HTTP fetch service — proxies fetch requests from the Background webview through Rust.
//!
//! On macOS, WKWebView blocks HTTP requests from custom protocol schemes (`passbolt://`).
//! The JS fetch polyfill intercepts `fetch('https://...')` calls, sends them through the
//! IPC event system, and this service makes the actual request via `reqwest`.

use std::collections::HashMap;

use log::{info, warn};
use tauri::AppHandle;

use crate::models::fetch_response::FetchResponse;
use crate::models::http_fetch_request::HttpFetchRequest;
use crate::models::ipc_message::{IpcMessage, unwrap_ipc_array};
use crate::services::topics::handlers;
use crate::state::AppState;
use crate::state::cookie_state::CookieState;

const PWNEDPASSWORDS_URL: &str = "https://api.pwnedpasswords.com";

/// Redirections followed for one request, at most.
const MAX_REDIRECTS: usize = 10;

/// Whether two URLs have the same scheme, host and port.
pub fn is_same_origin(first: &url::Url, second: &url::Url) -> bool {
    first.scheme() == second.scheme()
        && first.host_str() == second.host_str()
        && first.port_or_known_default() == second.port_or_known_default()
}

/// Follow a redirection only when it stays on the origin that answered.
///
/// The destination of a request is checked once, on the URL the caller gave.
/// Following a redirection to another origin would let an allowed host send
/// the request anywhere, so such a redirection is returned as it is instead.
fn same_origin_redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            return attempt.error("too many redirects");
        }
        let stays_on_origin = attempt
            .previous()
            .last()
            .map(|previous| is_same_origin(previous, attempt.url()))
            .unwrap_or(false);
        if stays_on_origin {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Build the HTTP client every proxied request goes through.
///
/// Panics if the client cannot be built: running with a client that follows
/// any redirection would be worse than not starting.
pub fn build_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(same_origin_redirect_policy())
        .build()
        .expect("the HTTP client could not be built")
}

/// Where an allowed request is going.
///
/// The two destinations do not get the same treatment: the Passbolt server
/// receives the session, a third party never does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestOrigin {
    /// The Passbolt server of the current account.
    Trusted,
    /// The pwned passwords range API, the only third party allowed.
    PwnedPasswords,
}

/// Classify the destination of a request, or `None` when it is not allowed.
pub fn classify_origin(url: &str, trusted_domain: Option<&str>) -> Option<RequestOrigin> {
    let is_trusted = trusted_domain
        .map(|domain| super::url_validation::is_trusted_origin(url, domain))
        .unwrap_or(false);
    if is_trusted {
        return Some(RequestOrigin::Trusted);
    }
    if super::url_validation::is_trusted_origin(url, PWNEDPASSWORDS_URL) {
        return Some(RequestOrigin::PwnedPasswords);
    }
    None
}

/// The `Cookie` header to attach to a request, if any.
///
/// The cookie jar holds the session of the Passbolt server: it is attached to
/// requests going there, and to no other host.
pub fn session_cookie_header(origin: RequestOrigin, cookies: &CookieState) -> Option<String> {
    match origin {
        RequestOrigin::Trusted => cookies.to_cookie_header(),
        RequestOrigin::PwnedPasswords => None,
    }
}

/// Request headers that identify the user to the Passbolt server.
const CREDENTIAL_HEADERS: [&str; 4] = ["cookie", "authorization", "proxy-authorization", "x-csrf-token"];

/// The request headers to forward to the destination.
///
/// The Passbolt server gets them all. A third party gets none of the headers
/// that carry the session or the CSRF token, whatever the caller asked for.
pub fn forwardable_headers(
    origin: RequestOrigin,
    headers: &HashMap<String, String>,
) -> Vec<(&String, &String)> {
    headers
        .iter()
        .filter(|(name, _value)| {
            origin == RequestOrigin::Trusted
                || !CREDENTIAL_HEADERS.contains(&name.to_ascii_lowercase().as_str())
        })
        .collect()
}

/// Store the cookies a response sets.
///
/// Only the Passbolt server may write to the cookie jar: a cookie set by a
/// third party would otherwise be sent back to the Passbolt server as if it
/// were part of its session.
pub fn harvest_cookies<'a>(
    origin: RequestOrigin,
    set_cookie_values: impl Iterator<Item = &'a str>,
    cookies: &CookieState,
) {
    if origin != RequestOrigin::Trusted {
        return;
    }
    for cookie_str in set_cookie_values {
        if let Some(name_value) = cookie_str.split(';').next() {
            if let Some((name, value)) = name_value.split_once('=') {
                cookies.set_cookie(name.trim(), value.trim());
                if cfg!(debug_assertions) {
                    eprintln!("[HTTP] Cookie harvested: {}", name.trim());
                }
            }
        }
    }
}

/// Handle HTTP fetch IPC request from Background.
pub fn handle_fetch_from_ipc(app: &AppHandle, state: &AppState, ipc: &IpcMessage) {
    let request_id = match &ipc.request_id {
        Some(id) => id.clone(),
        None => {
            warn!("[HTTP] fetch request without requestId — ignoring");
            return;
        }
    };

    let payload = match ipc.message.as_ref() {
        Some(message) => unwrap_ipc_array(message).clone(),
        None => {
            let response = IpcMessage::error(&request_id, Some(serde_json::json!("Missing request data")));
            handlers::forward_to_background(app, &response);
            return;
        }
    };

    let fetch_request: HttpFetchRequest = match serde_json::from_value(payload) {
        Ok(parsed) => parsed,
        Err(error) => {
            warn!("[HTTP] Invalid fetch request payload: {}", error);
            let response = IpcMessage::error(&request_id, Some(serde_json::json!("Invalid request data")));
            handlers::forward_to_background(app, &response);
            return;
        }
    };

    info!("[HTTP] {} {}", fetch_request.method, fetch_request.url);

    let trusted_domain = state.navigation.get_trusted_domain();
    let cookies = state.cookies.clone();
    let http_client = state.http_client.clone();
    let app_clone = app.clone();

    tauri::async_runtime::spawn(async move {
        let result = handle_fetch(
            &fetch_request,
            trusted_domain.as_deref(),
            &cookies,
            &http_client,
        ).await;

        let response = IpcMessage::success(&request_id, Some(result.into_value()));
        handlers::forward_to_background(&app_clone, &response);
    });
}

/// Execute HTTP fetch request.
pub async fn handle_fetch(
    request: &HttpFetchRequest,
    trusted_domain: Option<&str>,
    cookies: &CookieState,
    client: &reqwest::Client,
) -> FetchResponse {
    if cfg!(debug_assertions) {
        eprintln!("[HTTP] >>> {} {} headers={}", request.method, request.url, request.headers.len());
    }

    // SSRF prevention: compare parsed host+scheme, not string prefix.
    let Some(origin) = classify_origin(&request.url, trusted_domain) else {
        if cfg!(debug_assertions) {
            eprintln!("[HTTP] !!! BLOCKED untrusted domain: {} (trusted={:?})", request.url, trusted_domain);
        }
        return FetchResponse::error(403, &format!("Unauthorized domain: {}", request.url));
    };

    // Parse method
    let method: reqwest::Method = match request.method.parse() {
        Ok(parsed) => parsed,
        Err(_) => return FetchResponse::error(400, &format!("Invalid method: {}", request.method)),
    };

    // Handle OPTIONS preflight
    if method == reqwest::Method::OPTIONS {
        if cfg!(debug_assertions) {
            eprintln!("[HTTP] <<< OPTIONS preflight → 200");
        }
        return FetchResponse::preflight();
    }

    // Shared client for connection pooling
    let mut req_builder = client.request(method.clone(), &request.url);

    for (key, value) in forwardable_headers(origin, &request.headers) {
        req_builder = req_builder.header(key, value);
    }

    // Inject stored cookies (session, CSRF token, etc.) for the Passbolt server only.
    if let Some(cookie_header) = session_cookie_header(origin, cookies) {
        req_builder = req_builder.header("cookie", &cookie_header);
    }

    if let Some(ref body) = request.body {
        if !body.is_empty() {
            req_builder = req_builder.body(body.clone());
        }
    }

    // Send request
    let response = match req_builder.send().await {
        Ok(resp) => resp,
        Err(error) => {
            if cfg!(debug_assertions) {
                eprintln!("[HTTP] !!! request error: {}", error);
            }
            return FetchResponse::error(502, &format!("Request failed: {}", error));
        }
    };

    let status = response.status().as_u16();

    // Extract Set-Cookie headers, from the Passbolt server only
    let set_cookie_values = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|header_value| header_value.to_str().ok());
    harvest_cookies(origin, set_cookie_values, cookies);

    // Collect response headers
    let mut resp_headers = HashMap::new();
    for (key, value) in response.headers().iter() {
        if let Ok(str_value) = value.to_str() {
            resp_headers.insert(key.as_str().to_string(), str_value.to_string());
        }
    }

    // Read body as text
    let resp_body = match response.text().await {
        Ok(text) => text,
        Err(error) => {
            if cfg!(debug_assertions) {
                eprintln!("[HTTP] !!! body read error: {}", error);
            }
            return FetchResponse::error(502, &format!("Body read error: {}", error));
        }
    };

    if cfg!(debug_assertions) {
        eprintln!("[HTTP] <<< {} {} → {} ({}B)", method, request.url, status, resp_body.len());
    }

    FetchResponse::new(status, resp_headers, resp_body)
}
