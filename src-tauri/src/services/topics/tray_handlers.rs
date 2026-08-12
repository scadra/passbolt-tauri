//! Handler functions for the Tray popup webview.
//!
//! The tray popup is a third independent webview (alongside Rendered and
//! Background) that hosts `ExtQuickAccess`. It needs its own readiness
//! handshake and its own buffered-message drain because:
//!
//! - It has its own JS `IPCHandler` instance with a separate `renderedStore`
//!   Map and sessionStorage, so localStorage sync events must be replayed to
//!   it independently of the main rendered webview.
//! - Its boot timing is decoupled from rendered (created once at app startup,
//!   stays loaded across mode transitions, but only becomes user-visible on
//!   tray-icon click).
//!
//! Symmetric to `rendered_handlers::handle_rendered_ready` for the tray side.

use log::{debug, info, warn};
use tauri::{AppHandle, LogicalSize, Manager};

use crate::config;
use crate::models::ipc_message::IpcMessage;
use crate::state::AppState;
use super::handlers;

/// Tray popup signals it's mounted and listening on `tray-ipc-forward`.
/// Drain any localStorage updates that arrived before the listener was wired.
pub fn handle_tray_ready(app: &AppHandle, state: &AppState) {
    info!("[TrayTopic] Tray popup is ready");
    state.navigation.set_tray_ready(true);

    let messages = state.ipc.drain_pending_messages_tray();
    debug!("[TrayTopic] Draining {} pending tray messages", messages.len());
    for msg in messages {
        handlers::forward_to_tray(app, &msg);
    }

    // Mirror of the rendered-side handshake: if BG is already ready when the
    // tray popup mounts (e.g. user clicks tray icon long after app boot), tell
    // tray immediately so it can mount its React app. The reverse case (BG
    // becomes ready after tray) is handled in `handle_background_ready`.
    if state.navigation.is_background_ready() {
        info!("[TrayTopic] BG already ready — notifying tray");
        let mut bg_ready = IpcMessage::new(config::BACKGROUND_READY, None);
        bg_ready.request_id = Some(uuid::Uuid::new_v4().to_string());
        handlers::forward_to_tray(app, &bg_ready);
    }
}

/// Resize the popup window to match the body height reported by
/// `ManageQuickAccessMode` (a `ResizeObserver` in the popup React app emits
/// `passbolt.quickaccess.update-window-height` whenever its body height
/// changes — e.g. when the form switches between login / home / search).
/// Width is left untouched (set at creation to match `.quickaccess` styleguide).
pub fn handle_update_window_height(app: &AppHandle, ipc: &IpcMessage) {
    let Some(height) = ipc.message.as_ref().and_then(|message| message.as_f64()) else {
        warn!("[TrayTopic] update-window-height: missing or non-numeric payload");
        return;
    };

    // ResizeObserver can fire with 0 height during teardown — ignore.
    if height < 1.0 {
        return;
    }

    let Some(window) = app.get_webview_window(config::TRAY_WEBVIEW_LABEL) else {
        warn!("[TrayTopic] update-window-height: tray webview not found");
        return;
    };

    let Ok(current) = window.inner_size() else {
        warn!("[TrayTopic] update-window-height: failed to read current inner_size");
        return;
    };

    let scale_factor = window.scale_factor().unwrap_or(1.0);
    let logical_width = (current.width as f64) / scale_factor;

    let new_size = LogicalSize::new(logical_width, height);
    debug!(
        "[TrayTopic] resize popup: requested_height={} → applying {}x{} logical (was physical {}x{}, scale={})",
        height, logical_width, height, current.width, current.height, scale_factor
    );
    if let Err(error) = window.set_size(new_size) {
        warn!("[TrayTopic] update-window-height: set_size failed: {}", error);
    }
}
