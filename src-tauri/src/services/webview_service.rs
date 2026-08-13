//! Webview creation and lifecycle (navigation guards, security hardening, page load tracking).

use log::{debug, info, error, warn};
use tauri::{AppHandle, Manager, WebviewWindow, WindowEvent};

use crate::config;
use crate::state::{AppMode, AppState};
use crate::utils::url::to_webview_url;
use super::debug_service::{trace_debug, trace_page_lock};

/// Create both webviews with security hardening.
pub fn create_webviews(
    app: &AppHandle,
    mode: &AppMode,
    rendered_uuid: &str,
    background_uuid: &str,
) -> Result<(), tauri::Error> {
    create_rendered_webview(app, mode, rendered_uuid)?;
    create_background_webview(app, mode, background_uuid)?;
    Ok(())
}

// ── Tray popup webview ─────────────────────────────────────────

/// Create the borderless tray quick-access popup (hidden by default). Mode is
/// always `AppMode::Tray`. See `tauri/features/14 - System Tray.md`.
///
/// Note on multi-screen positioning: tao 0.34.8 has a bug in
/// `platform_impl/macos/util/mod.rs::window_position` that mixes physical
/// pixels with logical points, breaking cross-screen popup placement on
/// macOS. We do not attempt to position the popup near the tray click — it
/// appears at Tauri's default location (typically primary screen). To be
/// addressed once tao is patched upstream.
pub fn create_tray_popup(app: &AppHandle, uuid: &str) -> Result<(), tauri::Error> {
    let url = build_webview_url("rendered-webview", uuid, &AppMode::Tray);
    let webview_url = to_webview_url(&url);

    // Force creation at primary's top-left so the WKWebView's CALayer
    // surface is bound to primary's CGDisplay from birth. macOS does not
    // migrate the surface when the NSWindow later moves across screens, so
    // we accept the multi-screen limitation: popup always lives on primary.
    let window = tauri::WebviewWindowBuilder::new(
        app,
        config::TRAY_WEBVIEW_LABEL,
        webview_url,
    )
    .use_https_scheme(cfg!(target_os = "windows"))
    .title("Passbolt Quick Access")
    // Width matches `.quickaccess { width: 38rem }` in the styleguide CSS
    // (10px root font-size → 380px). Height is a generous initial size
    // covering both the auth-mode login form (~500-550px) and the
    // workspace-mode home page (~600px) until the popup emits
    // `passbolt.quickaccess.update-window-height` via a ResizeObserver to
    // adjust precisely.
    .inner_size(380.0, 600.0)
    .position(0.0, 0.0)
    .resizable(false)
    .decorations(false)
    .skip_taskbar(true)
    .always_on_top(true)
    .visible(false)
    .focused(false)
    .devtools(cfg!(debug_assertions))
    .build()?;

    if let Err(error) = super::webview_security::harden(&window) {
        error!("[Webview] Failed to harden tray popup: {}", error);
    }

    // Debug builds: pre-open DevTools so it's available the moment the popup
    // first becomes visible — saves having to right-click before the
    // focus-loss auto-hide triggers.
    #[cfg(debug_assertions)]
    window.open_devtools();

    let window_for_event = window.clone();
    window.on_window_event(move |event| {
        handle_tray_popup_window_event(&window_for_event, event);
    });

    info!("Tray popup created (uuid: {})", uuid);
    Ok(())
}

/// Auto-dismiss the popup when it loses focus — standard quick-access UX.
/// Disabled in debug builds so DevTools doesn't yank the popup shut on focus
/// switch.
fn handle_tray_popup_window_event(window: &WebviewWindow, event: &WindowEvent) {
    #[cfg(debug_assertions)]
    let _ = (window, event);

    #[cfg(not(debug_assertions))]
    if let WindowEvent::Focused(false) = event {
        if let Err(error) = window.hide() {
            warn!("[Webview] tray popup hide on blur failed: {}", error);
        }
    }
}

// ── Rendered webview ──────────────────────────────────────────

fn create_rendered_webview(
    app: &AppHandle,
    mode: &AppMode,
    uuid: &str,
) -> Result<(), tauri::Error> {
    let url = build_webview_url("rendered-webview", uuid, mode);
    let webview_url = to_webview_url(&url);
    let app_for_nav = app.clone();
    let app_for_new_window = app.clone();
    let app_for_page_load = app.clone();

    let window = tauri::WebviewWindowBuilder::new(
        app,
        config::RENDERED_WEBVIEW_LABEL,
        webview_url,
    )
    .use_https_scheme(cfg!(target_os = "windows"))
    .title("Passbolt")
    .inner_size(1024.0, 768.0)
    .visible(false)
    .devtools(cfg!(debug_assertions))
    .on_navigation(move |url| {
        super::navigation_service::rendered_navigation_starting(&app_for_nav, url)
    })
    .on_new_window(move |url, _features| {
        trace_debug(&format!("[on_new_window] Rendered: {}", url.as_str()));
        super::navigation_service::handle_new_window_requested(&app_for_new_window, url.as_str());
        tauri::webview::NewWindowResponse::Deny
    })
    .on_page_load(move |_webview, payload| {
        handle_rendered_page_load(&app_for_page_load, &payload);
    })
    .build()?;

    if let Err(error) = super::webview_security::harden(&window) {
        error!("[Webview] Failed to harden rendered webview: {}", error);
    }

    // IPC listener is registered globally at setup; no per-webview listener.

    let window_for_event = window.clone();
    window.on_window_event(move |event| {
        handle_rendered_window_event(&window_for_event, event);
    });

    #[cfg(debug_assertions)]
    window.open_devtools();
    let _ = window.show();

    info!("Rendered webview created (uuid: {})", uuid);
    Ok(())
}

/// Intercept close and (on Windows) minimize so the main window hides into the
/// system tray instead of either quitting or being suspended by the OS.
///
/// `window.minimize()` on Windows is what triggers the parent process to be
/// suspended after a few seconds — see `tauri/features/14 - System Tray.md`.
/// Hiding keeps the process OS-active without consuming a taskbar slot.
fn handle_rendered_window_event(window: &WebviewWindow, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            debug!("[Webview] CloseRequested intercepted — hiding to tray");
            api.prevent_close();
            if let Err(error) = window.hide() {
                warn!("[Webview] hide on close failed: {}", error);
            }
        }
        #[cfg(target_os = "windows")]
        WindowEvent::Resized(_) => {
            if let Ok(true) = window.is_minimized() {
                debug!("[Webview] Minimize intercepted on Windows — hiding to tray");
                if let Err(error) = window.hide() {
                    warn!("[Webview] hide on minimize failed: {}", error);
                }
            }
        }
        _ => {}
    }
}

fn handle_rendered_page_load(
    app: &AppHandle,
    payload: &tauri::webview::PageLoadPayload<'_>,
) {
    let state = app.state::<AppState>();
    match payload.event() {
        tauri::webview::PageLoadEvent::Started => {
            trace_page_lock(">>> set_rv_page_loaded(false)");
            log::info!("[PAGE] Rendered started: {}", payload.url());
            state.navigation.set_rendered_page_loaded(false);
            trace_page_lock("<<< set_rv_page_loaded(false)");
        }
        tauri::webview::PageLoadEvent::Finished => {
            trace_page_lock(">>> set_rv_page_loaded(true)");
            log::info!("[PAGE] Rendered finished: {}", payload.url());
            state.navigation.set_rendered_page_loaded(true);
            trace_page_lock("<<< set_rv_page_loaded(true)");

            check_mfa_completion(app, &state, payload);
        }
    }
}

/// MFA completion is detected on `page_load` (not `on_navigation`) because the
/// terminal redirect after MFA fires after the page commits, not before.
fn check_mfa_completion(
    app: &AppHandle,
    state: &AppState,
    payload: &tauri::webview::PageLoadPayload<'_>,
) {
    if !state.navigation.is_mfa_active() {
        return;
    }
    let Some(domain) = state.navigation.get_trusted_domain() else {
        return;
    };
    let url_string = payload.url().to_string();
    if !crate::services::mfa_service::has_mfa_completed(&url_string, &domain) {
        return;
    }
    log::info!("[PAGE] MFA terminal redirect detected — triggering workspace transition");
    super::navigation_service::handle_mfa_completed_from_page_load(app, state);
}

// ── Background webview ────────────────────────────────────────

fn create_background_webview(
    app: &AppHandle,
    mode: &AppMode,
    uuid: &str,
) -> Result<(), tauri::Error> {
    let url = build_webview_url("background-webview", uuid, mode);
    let webview_url = to_webview_url(&url);
    let app_for_nav = app.clone();
    let app_for_page_load = app.clone();

    let window = tauri::WebviewWindowBuilder::new(
        app,
        config::BACKGROUND_WEBVIEW_LABEL,
        webview_url,
    )
    .use_https_scheme(cfg!(target_os = "windows"))
    .title("Passbolt Background")
    .visible(false)
    .skip_taskbar(true)
    .devtools(cfg!(debug_assertions))
    .on_navigation(move |url| {
        super::navigation_service::background_navigation_starting(&app_for_nav, url)
    })
    .on_new_window(|url, _features| {
        trace_debug(&format!("[on_new_window] Background: {}", url.as_str()));
        tauri::webview::NewWindowResponse::Deny
    })
    .on_page_load(move |_webview, payload| {
        handle_background_page_load(&app_for_page_load, &payload);
    })
    .build()?;

    // Apply platform-specific security settings (swipe, zoom, link preview, etc.)
    if let Err(error) = super::webview_security::harden(&rendered_window) {
        error!("[Webview] Failed to harden rendered webview: {}", error);
    }

    // Register IPC listener scoped to this webview (source filtering).
    // This ensures only events emitted by the Rendered webview's JS are processed
    // by RenderedTopicService — equivalent of the C# canNavigate(webviewSender.Source) pattern.
    super::ipc_listener_service::register_rendered_listener(&rendered_window);

    // Show after hardening (debug: also open devtools)
    #[cfg(debug_assertions)]
    rendered_window.open_devtools();
    let _ = rendered_window.show();

    info!("Rendered webview created (uuid: {})", rendered_uuid);

    // --- Background webview ---
    let app_for_bg_nav = app.clone();
    let app_for_bg = app.clone();
    #[cfg(target_os = "windows")]
    let background_webview_url = tauri::WebviewUrl::External(config::to_navigation_url(&background_url).parse().unwrap());
    #[cfg(not(target_os = "windows"))]
    let background_webview_url = tauri::WebviewUrl::CustomProtocol(background_url.parse().unwrap());

    let background_window = tauri::WebviewWindowBuilder::new(
        app,
        config::BACKGROUND_WEBVIEW_LABEL,
        background_webview_url,
    )
    .use_https_scheme(cfg!(target_os = "windows"))
    .title("Passbolt Background")
    .visible(false) // Background webview is always hidden
    .skip_taskbar(true)
    .devtools(cfg!(debug_assertions))
    // Navigation guard — equivalent of MainPage.Background_NavigationStarting in C#.
    .on_navigation(move |url| {
        super::navigation_service::background_navigation_starting(&app_for_bg_nav, url)
    })
    // Block all window.open / target=_blank.
    .on_new_window(|url, _features| {
        if cfg!(debug_assertions) {
            eprintln!("[on_new_window] Background: {}", url.as_str());
        }
        tauri::webview::NewWindowResponse::Deny
    })
    .on_page_load(move |_wv, payload| {
        let state = app_for_bg.state::<AppState>();
        match payload.event() {
            tauri::webview::PageLoadEvent::Started => {
                log::info!("[PAGE] Background started: {}", payload.url());
                state.navigation.set_background_page_loaded(false);
            }
            tauri::webview::PageLoadEvent::Finished => {
                log::info!("[PAGE] Background finished: {}", payload.url());
                state.navigation.set_background_page_loaded(true);
            }
        }
    })
    .build()?;

    // Apply platform-specific security settings
    if let Err(error) = super::webview_security::harden(&background_window) {
        error!("[Webview] Failed to harden background webview: {}", error);
    }

    // Register IPC listener scoped to this webview (source filtering).
    // This ensures only events emitted by the Background webview's JS are processed
    // by BackgroundTopicService — preventing cross-webview impersonation.
    super::ipc_listener_service::register_background_listener(&background_window);

    #[cfg(debug_assertions)]
    background_window.open_devtools();

    info!("Background webview created (uuid: {})", background_uuid);

    Ok(())
}

/// Build the browser-visible origin prefix for a webview.
///
/// Uses the trusted domain for cookie sharing on Windows (auth/workspace).
/// Used by `navigation_service` to validate that a webview only navigates
/// to URLs on its own origin.
pub fn build_origin(uuid: &str) -> String {
    config::browser_origin(uuid)
}

/// Build the `passbolt://{uuid}.passbolt.localhost/apps/{webview}/index-{mode}.html` URL.
///
/// This is the internal URL format (Tauri normalises it). On Windows,
/// `to_navigation_url()` converts it to the browser format for navigation.
pub fn build_webview_url(webview_dir: &str, uuid: &str, mode: &AppMode) -> String {
    let mode_suffix = match mode {
        AppMode::Import => "import",
        AppMode::Auth => "auth",
        AppMode::Workspace => "workspace",
    };
    format!(
        "{}://{}{}/apps/{}/index-{}.html",
        config::PROTOCOL_SCHEME,
        uuid,
        config::DOMAIN_SUFFIX,
        webview_dir,
        mode_suffix,
    )
}
