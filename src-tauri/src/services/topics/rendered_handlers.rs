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

/// Register the RBAC request for response interception, then forward to Background.
pub fn handle_rbac_request(app: &AppHandle, state: &AppState, ipc: IpcMessage) {
    if let Some(ref id) = ipc.request_id {
        state.ipc.add_pending_request(id, &ipc.topic);
    }
    handlers::forward_to_background(app, &ipc);
}
