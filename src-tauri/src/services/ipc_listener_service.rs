//! Registers IPC event listeners that route messages from the JS webviews
//! into the Rust topic services.
//!
//! ## Three apps, three channels
//!
//! Three independent webview-side "apps" each get their own dedicated event
//! channel pair (incoming + outgoing forward):
//!
//! - Main Rendered:    `rendered-ipc-message`  / `rendered-ipc-forward`
//! - Tray quick-access: `tray-ipc-message`     / `tray-ipc-forward`
//! - Background:       `background-ipc-message` / `background-ipc-forward`
//!
//! Each channel name has exactly **one** Rust listener registered via
//! `app.listen()`. With distinct channel names, the listener that fires
//! already knows which webview the event came from — channel name = source
//! identity. No need for `webview.listen()` per-window scoping (which is a
//! filter on event *targets*, not sources, and so does not deliver per-source
//! isolation under JS broadcast `emit()`).
//!
//! ## Origin tracking on responses
//!
//! When the popup or main rendered emit a `port.request()`, Rust forwards to
//! Background, Background eventually replies on `background-ipc-message` with
//! `topic=requestId`. The reply listener (Background) has no idea which
//! `*-ipc-message` channel originated the request. To route the response
//! correctly we tag the `requestId` with its `WebviewOrigin` at registration
//! time (see `state/ipc_state.rs`) and look it up on reply.
//!
//! ## History note
//!
//! Earlier versions registered listeners via `webview.listen()` and assumed
//! the call scoped events to that webview. In Tauri 2 this is wrong — JS
//! `@tauri-apps/api/event::emit()` broadcasts to *every* listener of the same
//! event name. When both the main rendered and the tray popup registered
//! `rendered-ipc-message`, every emit triggered both handlers, and any
//! request/response controller (`desktopAuthenticate`, …) ran twice → the
//! second POST stage2 returned 409. The fix is the 3-channel split.

use log::{debug, error};
use tauri::{AppHandle, Listener, Manager};

use crate::config;
use crate::models::ipc_message::IpcMessage;
use crate::services::background_topic_service::BackgroundTopicService;
use crate::services::rendered_topic_service::RenderedTopicService;
use crate::state::AppState;
use crate::state::ipc_state::WebviewOrigin;

/// Register the three IPC channel listeners once, at app setup.
pub fn register_listeners(app: &AppHandle) {
    register_rendered_listener(app);
    register_tray_listener(app);
    register_background_listener(app);
}

fn register_rendered_listener(app: &AppHandle) {
    let rendered_service = RenderedTopicService::default();
    let app_handle = app.clone();

    app.listen(config::RENDERED_IPC_MESSAGE, move |event| {
        let payload_str = event.payload();
        if let Some(result) = parse_ipc_payload(payload_str) {
            match result {
                Ok(ipc) => {
                    let state = app_handle.state::<AppState>();
                    rendered_service.handle(&app_handle, &state, ipc, WebviewOrigin::Rendered);
                }
                Err(parse_error) => {
                    error!("[IPC] Failed to parse rendered message: {} — payload: {}", parse_error, payload_str);
                }
            }
        }
    });

    debug!("[IPC] Rendered listener registered ({})", config::RENDERED_IPC_MESSAGE);
}

fn register_tray_listener(app: &AppHandle) {
    let tray_service = RenderedTopicService::default();
    let app_handle = app.clone();

    app.listen(config::TRAY_IPC_MESSAGE, move |event| {
        let payload_str = event.payload();
        // Log the size only: the tray sends passphrases and decrypted secrets.
        debug!("[IPC tray] >>> raw payload ({} bytes)", payload_str.len());
        if let Some(result) = parse_ipc_payload(payload_str) {
            match result {
                Ok(ipc) => {
                    debug!(
                        "[IPC tray] >>> parsed: topic={} requestId={:?} status={:?}",
                        ipc.topic, ipc.request_id, ipc.status
                    );
                    let state = app_handle.state::<AppState>();
                    tray_service.handle(&app_handle, &state, ipc, WebviewOrigin::Tray);
                }
                Err(parse_error) => {
                    error!("[IPC tray] parse error: {} — payload: {}", parse_error, payload_str);
                }
            }
        } else {
            debug!("[IPC tray] >>> empty/null payload, skipping");
        }
    });

    debug!("[IPC] Tray listener registered ({})", config::TRAY_IPC_MESSAGE);
}

fn register_background_listener(app: &AppHandle) {
    let background_service = BackgroundTopicService;
    let app_handle = app.clone();

    app.listen(config::BACKGROUND_IPC_MESSAGE, move |event| {
        let payload_str = event.payload();
        if let Some(result) = parse_ipc_payload(payload_str) {
            match result {
                Ok(ipc) => {
                    let state = app_handle.state::<AppState>();
                    background_service.handle(&app_handle, &state, ipc);
                }
                Err(parse_error) => {
                    error!("[IPC] Failed to parse background message: {} — payload: {}", parse_error, payload_str);
                }
            }
        }
    });

    debug!("[IPC] Background listener registered ({})", config::BACKGROUND_IPC_MESSAGE);
}

/// Parse IPC payload. Returns `None` for null/empty payloads.
pub fn parse_ipc_payload(payload: &str) -> Option<Result<IpcMessage, serde_json::Error>> {
    let trimmed = payload.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return None;
    }
    Some(serde_json::from_str::<IpcMessage>(trimmed))
}
