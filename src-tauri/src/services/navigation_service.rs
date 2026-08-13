//! Navigation guards for webview security boundaries.
//!
//! Each webview has a unique origin (`passbolt://{uuid}.passbolt.local`) and
//! may only navigate to URLs on its own origin. Cross-webview navigation is
//! blocked so a compromised script in Rendered cannot reach Background's origin
//! (where the private key lives).

use log::info;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::config;
use crate::services::mfa_service;
use crate::services::topics::handlers;
use crate::services::webview_service;
use crate::state::{AppMode, AppState};

/// URL prefixes allowed to open in the system browser (prefix match).
const ALLOWED_EXTERNAL_PREFIXES: &[&str] = &[
    "https://help.passbolt.com/",
    "https://www.passbolt.com/",
];

/// URLs allowed to open in the system browser (exact match).
const ALLOWED_EXTERNAL_EXACT: &[&str] = &[
    "https://en.wikipedia.org/wiki/Phishing",
];

// ── Webview Navigation ────────────────────────────────────────

/// Navigate both webviews to the given mode (resets state).
///
/// Entering `Auth` always wipes the in-memory cookie jar. The Passbolt API
/// rotates a `passbolt_mfa` cookie on every pre-auth response; if we keep
/// echoing it back, the server treats us as a half-completed MFA session and
/// 403s every request, including `/auth/verify.json`.
pub fn navigate_both_webviews(app: &AppHandle, state: &AppState, mode: AppMode) {
    if matches!(mode, AppMode::Auth) {
        state.cookies.clear();
    }
    state.reset_for_navigation();
    state.navigation.set_mode(mode.clone());
    let background_url = webview_service::build_webview_url(
        "background-webview",
        &state.navigation.get_background_uuid(),
        &mode,
    );
    let rendered_url = webview_service::build_webview_url(
        "rendered-webview",
        &state.navigation.get_rendered_uuid(),
        &mode,
    );
    handlers::navigate_webview(app, config::BACKGROUND_WEBVIEW_LABEL, &background_url);
    handlers::navigate_webview(app, config::RENDERED_WEBVIEW_LABEL, &rendered_url);
}

/// Reload both webviews at current mode.
pub fn navigate_to_current_mode(app: &AppHandle, state: &AppState) {
    let mode = state.navigation.get_mode();
    info!("[NavigationService] Navigating both webviews to {:?}", mode);
    navigate_both_webviews(app, state, mode);
}

// ── Rendered WebView ───────────────────────────────────────────

/// Rendered webview navigation guard.
pub fn rendered_navigation_starting(app: &AppHandle, url: &tauri::Url) -> bool {
    let state = app.state::<AppState>();
    let url_str = url.to_string();

    // Allow navigation to this webview's own origin
    let rendered_origin = webview_service::build_origin(&state.navigation.get_rendered_uuid());
    if url_str.starts_with(&rendered_origin) {
        return true;
    }

    // From here, URL is external (not on Rendered's origin).
    // Only allowed during MFA on the trusted domain.

    // Navigation guard
    if !allow_rendered_navigation(&url_str, &state) {
        // Session expiry: API redirects to /auth/login → delegate to auth service
        if url.path().ends_with("/auth/login") {
            info!("[NavigationService] Session expired — delegating to auth service");
            crate::services::auth_service::handle_session_expiry(app, &state);
        }
        return false;
    }

    // Detect MFA completion immediately on redirect (before the page loads).
    // The MFA cookie is already set (from the 302 Set-Cookie header).
    // Block the redirect so the user stays on the MFA page until workspace is ready.
    if state.navigation.is_mfa_active() {
        if let Some(domain) = state.navigation.get_trusted_domain() {
            if crate::services::mfa_service::has_mfa_completed(&url_str, &domain) {
                log::info!("[NavigationService] MFA completed (detected in on_navigation)");
                crate::services::auth_service::handle_mfa_completed(app, &state);
                return false; // Block the redirect — stay on MFA page until workspace is ready
            }
        }
    }

    true
}

/// Check if a URL is allowed for the Rendered webview.
fn allow_rendered_navigation(url: &str, state: &AppState) -> bool {
    // During MFA: allow MFA URLs on the trusted domain
    if state.navigation.is_mfa_active() {
        if let Some(domain) = state.navigation.get_trusted_domain() {
            if mfa_service::is_mfa_url(url, &domain) {
                return true;
            }
        }
    }
    false
}

/// Trigger workspace transition after MFA completion (from page load).
pub fn handle_mfa_completed_from_page_load(app: &AppHandle, _state: &AppState) {
    let state = app.state::<AppState>();
    crate::services::auth_service::handle_mfa_completed(app, &state);
}

// ── New Window Requests ────────────────────────────────────────

/// Handle a new window request from the Rendered webview.
/// Opens whitelisted URLs in the system browser, blocks everything else.
pub fn handle_new_window_requested(app: &AppHandle, url: &str) {
    if cfg!(debug_assertions) {
        eprintln!("[NavigationService] handle_new_window_requested: url={}", url);
    }

    let is_allowed = ALLOWED_EXTERNAL_PREFIXES.iter().any(|prefix| url.starts_with(prefix))
        || ALLOWED_EXTERNAL_EXACT.contains(&url);

    if cfg!(debug_assertions) {
        eprintln!("[NavigationService] is_allowed={} for url={}", is_allowed, url);
    }

    if is_allowed {
        info!("[NavigationService] Opening whitelisted URL in browser: {}", url);
        match app.opener().open_url(url, None::<&str>) {
            Ok(_) => {
                if cfg!(debug_assertions) {
                    eprintln!("[NavigationService] opener.open_url succeeded for {}", url);
                }
            }
            Err(error) => {
                log::error!("[NavigationService] Failed to open URL: {}", error);
                if cfg!(debug_assertions) {
                    eprintln!("[NavigationService] opener.open_url FAILED: {} — url={}", error, url);
                }
            }
        }
    } else {
        info!("[NavigationService] Blocked new window request: {}", url);
        if cfg!(debug_assertions) {
            eprintln!("[NavigationService] BLOCKED (not whitelisted): {}", url);
        }
    }
}

// ── Background WebView ─────────────────────────────────────────

/// Background webview navigation guard (origin-locked, private key defense in depth).
pub fn background_navigation_starting(app: &AppHandle, url: &tauri::Url) -> bool {
    let state = app.state::<AppState>();
    let background_origin = webview_service::build_origin(&state.navigation.get_background_uuid());
    let url_str = url.to_string();

    if url_str.starts_with(&background_origin) {
        info!("[NavigationService] Background allowed: {}", url_str);
        return true;
    }

    log::warn!("[NavigationService] Background blocked: {} (expected origin: {})", url_str, background_origin);
    false
}
