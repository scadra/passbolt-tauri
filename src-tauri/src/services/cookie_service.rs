//! Cookie service — centralizes cookie operations between Rust state and WKWebView.
//!
//! Three operations:
//! 1. Read a cookie by name from `CookieState` (for the Background webview's cookie polyfill)
//! 2. Inject all stored cookies into a WKWebView (before MFA navigation)
//! 3. Extract cookies from a WKWebView back into `CookieState` (after MFA completion)

use cookie::SameSite;
use log::{info, warn};
use tauri::AppHandle;
use tauri::webview::WebviewWindow;

use crate::models::ipc_message::{IpcMessage, unwrap_ipc_array};
use crate::services::topics::handlers;
use crate::state::AppState;
use crate::state::cookie_state::CookieState;

/// Handle get-cookie IPC request from Background.
pub fn handle_get_cookie_ipc(app: &AppHandle, state: &AppState, ipc: &IpcMessage) {
    let cookie_name = ipc.message.as_ref()
        .map(unwrap_ipc_array)
        .and_then(|value| value.as_str())
        .unwrap_or("");

    let cookie_value = get_cookie(&state.cookies, cookie_name);

    if let Some(ref request_id) = ipc.request_id {
        let value = match cookie_value {
            Some(found) => serde_json::Value::String(found),
            None => serde_json::Value::Null,
        };
        let response = IpcMessage::success(request_id, Some(value));
        handlers::forward_to_background(app, &response);
    }
}

/// Read a single cookie value by name from the in-memory cookie store.
pub fn get_cookie(cookies: &CookieState, name: &str) -> Option<String> {
    cookies.get_cookie(name)
}

/// Inject stored cookies into WKWebView (secure, httpOnly).
pub fn inject_cookies_into_webview(
    webview: &WebviewWindow,
    cookies: &CookieState,
    domain: &str,
) {
    let domain_host = domain
        .trim_start_matches("https://")
        .trim_start_matches("http://");

    let all_cookies = cookies.get_all_cookies();
    let names_to_inject: Vec<String> = all_cookies.iter().map(|(name, _)| name.clone()).collect();
    info!(
        "[CookieService] DIAG inject start: domain_host={} count={} names={:?}",
        domain_host, all_cookies.len(), names_to_inject
    );

    let mut injected_ok = 0_usize;
    for (name, value) in all_cookies {
        let base = tauri::webview::Cookie::new(&name, &value);
        let cookie = tauri::webview::Cookie::build(base)
            .domain(domain_host)
            .path("/")
            .secure(true)
            .http_only(true)
            .same_site(SameSite::Lax)
            .build();
        match webview.set_cookie(cookie) {
            Ok(_) => injected_ok += 1,
            Err(error) => warn!("[CookieService] Failed to inject cookie {}: {}", name, error),
        }
    }
    info!(
        "[CookieService] DIAG inject done: set_cookie Ok={}/{}",
        injected_ok, names_to_inject.len()
    );

    // Immediate readback: ask WKWebView what cookies it has for the domain
    // right now. If the count is lower than what we just injected, set_cookie
    // is async-pending and the imminent navigation will race it.
    if let Ok(url) = format!("https://{}/", domain_host).parse::<tauri::Url>() {
        match webview.cookies_for_url(url) {
            Ok(visible) => {
                let visible_names: Vec<&str> = visible.iter().map(|cookie| cookie.name()).collect();
                info!(
                    "[CookieService] DIAG post-inject readback: WKWebView reports {} cookies visible for https://{}/ — names={:?}",
                    visible.len(), domain_host, visible_names
                );
            }
            Err(error) => warn!("[CookieService] DIAG readback failed: {}", error),
        }
    }
}

/// Extract cookies from WKWebView into `CookieState`. Returns count extracted.
pub fn extract_cookies_from_webview(
    webview: &WebviewWindow,
    cookie_state: &CookieState,
    domain: &str,
) -> usize {
    let url = match domain.parse::<tauri::Url>() {
        Ok(parsed) => parsed,
        Err(_) => {
            warn!("[CookieService] Failed to parse domain as URL: {}", domain);
            return 0;
        }
    };

    match webview.cookies_for_url(url) {
        Ok(cookies) => {
            let count = cookies.len();
            for cookie in &cookies {
                cookie_state.set_cookie(cookie.name(), cookie.value());
            }
            info!("[CookieService] Extracted {} cookies from WKWebView", count);
            count
        }
        Err(error) => {
            warn!("[CookieService] Failed to extract cookies: {}", error);
            0
        }
    }
}
