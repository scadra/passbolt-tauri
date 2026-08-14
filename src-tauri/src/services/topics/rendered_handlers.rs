//! Handler functions for Rendered webview special topics.

use log::{debug, info, warn};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::config;
use crate::models::ipc_message::IpcMessage;
use crate::state::AppState;
use crate::state::ipc_state::WebviewOrigin;
use super::handlers;

/// Public passbolt website used by the styleguide's getting-started link.
const PASSBOLT_GETTING_STARTED_URL: &str = "https://www.passbolt.com/start";

/// Handle Rendered ready; complete bilateral handshake if both ready.
pub fn handle_rendered_ready(app: &AppHandle, state: &AppState) {
    info!("[RenderedTopic] Rendered is ready");
    state.navigation.set_rendered_ready(true);

    // Drain pending messages (localStorage updates buffered during init)
    let messages = state.ipc.drain_pending_messages();
    debug!("[RenderedTopic] Draining {} pending messages", messages.len());
    for msg in messages {
        handlers::forward_to_rendered(app, &msg);
    }

    // Bilateral handshake: if both ready, notify both webviews.
    // request_id is required by the JS controllers' _exec wrapper, which emits
    // a SUCCESS reply on it; Rust has no listener for these UUIDs so the reply
    // is ignored, but emitting without a requestId crashed IPCHandler.emit.
    if state.navigation.is_background_ready() {
        info!("[RenderedTopic] Both ready — sending bilateral handshake");
        let mut bg_ready = IpcMessage::new(config::BACKGROUND_READY, None);
        bg_ready.request_id = Some(uuid::Uuid::new_v4().to_string());
        handlers::forward_to_rendered(app, &bg_ready);

        let mut rv_ready = IpcMessage::new(config::RENDERED_READY, None);
        rv_ready.request_id = Some(uuid::Uuid::new_v4().to_string());
        handlers::forward_to_background(app, &rv_ready);
    }
}

pub fn handle_asset_fetch(app: &AppHandle, ipc: &IpcMessage, origin: WebviewOrigin) {
    use crate::models::ipc_message::unwrap_ipc_array;

    let Some(request_id) = ipc.request_id.clone() else {
        warn!("asset-fetch called without requestId");
        return;
    };

    let asset_path = ipc.message.as_ref()
        .map(unwrap_ipc_array)
        .and_then(|value| value.as_str())
        .unwrap_or("");

    let result = crate::services::asset_service::resolve_asset(asset_path);
    let response = IpcMessage::success(&request_id, Some(result.into_value()));
    handlers::forward_to_origin(app, &response, origin);
}

/// Reload both webviews at current mode.
pub fn handle_reload(app: &AppHandle, state: &AppState) {
    info!("[RenderedTopic] Reloading both webviews");
    crate::services::navigation_service::navigate_to_current_mode(app, state);
}

/// Queue RBAC request for response interception.
pub fn handle_rbac_request(app: &AppHandle, state: &AppState, ipc: IpcMessage) {
    if let Some(ref id) = ipc.request_id {
        state.ipc.add_pending_request(id, &ipc.topic);
    }
    handlers::forward_to_background(app, &ipc);
}

/// Tray popup → restore main rendered window. Mirrors the tray-menu
/// "Open Passbolt" path so users get the same effect from inside the popup.
pub fn handle_tray_show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(config::RENDERED_WEBVIEW_LABEL) else {
        warn!(
            "[RenderedTopic] Cannot show main window: '{}' not found",
            config::RENDERED_WEBVIEW_LABEL
        );
        return;
    };
    let _ = window.unminimize();
    if let Err(error) = window.show() {
        warn!("[RenderedTopic] window.show() failed: {}", error);
    }
    if let Err(error) = window.set_focus() {
        debug!("[RenderedTopic] window.set_focus(): {}", error);
    }
}

/// Tray popup → hide itself. Used after the popup completes its action and
/// wants to dismiss without waiting for focus loss.
pub fn handle_tray_hide_popup(app: &AppHandle) {
    let Some(window) = app.get_webview_window(config::TRAY_WEBVIEW_LABEL) else {
        debug!("[RenderedTopic] Tray popup not found, ignoring hide");
        return;
    };
    if let Err(error) = window.hide() {
        warn!("[RenderedTopic] popup hide failed: {}", error);
    }
}

/// Open the public Passbolt getting-started page in the OS default browser.
/// Called by `ExtQuickAccess` when the user has no account yet.
pub fn handle_open_getting_started(app: &AppHandle, ipc: &IpcMessage, origin: WebviewOrigin) {
    open_url_in_browser(app, PASSBOLT_GETTING_STARTED_URL);
    answer_request(app, ipc, origin);
}

/// Bring the main rendered window forward — the desktop equivalent of "open
/// the passbolt server in a new tab" from the browser-extension popup. The
/// main webview is already on the right page (MFA URL after `require_mfa`,
/// or workspace home after login), so showing + focusing it is enough.
/// Called by `ExtQuickAccess.mfaRequiredCallback` when MFA is needed after
/// a tray-popup login.
pub fn handle_open_trusted_domain(
    app: &AppHandle,
    _state: &AppState,
    ipc: &IpcMessage,
    origin: WebviewOrigin,
) {
    if let Some(window) = app.get_webview_window(config::RENDERED_WEBVIEW_LABEL) {
        if let Err(error) = window.show() {
            warn!("[RenderedTopic] main window show failed: {}", error);
        }
        if let Err(error) = window.set_focus() {
            warn!("[RenderedTopic] main window set_focus failed: {}", error);
        }
        if let Err(error) = window.unminimize() {
            // unminimize fails when the window isn't minimized — not an error.
            log::debug!("[RenderedTopic] main window unminimize: {}", error);
        }
    } else {
        warn!("[RenderedTopic] open-trusted-domain: main rendered window not found");
    }
    answer_request(app, ipc, origin);
}

/// Hide the popup (no-op on the main rendered window — it's the popup that
/// emits this topic when the user dismisses the quick-access view).
pub fn handle_active_tab_close(app: &AppHandle, ipc: &IpcMessage, origin: WebviewOrigin) {
    if let Some(window) = app.get_webview_window(config::TRAY_WEBVIEW_LABEL) {
        if let Err(error) = window.hide() {
            warn!("[RenderedTopic] active-tab.close hide failed: {}", error);
        }
    }
    answer_request(app, ipc, origin);
}

fn open_url_in_browser(app: &AppHandle, url: &str) {
    info!("[RenderedTopic] Opening URL in browser: {}", url);
    if let Err(error) = app.opener().open_url(url, None::<&str>) {
        warn!("[RenderedTopic] open_url failed: {}", error);
    }
}

/// Send a SUCCESS reply for a `port.request(...)` call on the originator's
/// forward channel only — no broadcast.
fn answer_request(app: &AppHandle, ipc: &IpcMessage, origin: WebviewOrigin) {
    let Some(request_id) = ipc.request_id.as_deref() else {
        return;
    };
    let response = IpcMessage::success(request_id, None);
    handlers::forward_to_origin(app, &response, origin);
}
