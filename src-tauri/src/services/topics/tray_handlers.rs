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
