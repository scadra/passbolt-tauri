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
use tauri::{Listener, Manager, WebviewWindow};

use crate::config;
use crate::models::ipc_message::IpcMessage;
use crate::services::background_topic_service::BackgroundTopicService;
use crate::services::rendered_topic_service::RenderedTopicService;
use crate::state::AppState;

/// Register the IPC listener on the Rendered webview.
///
/// Uses `webview.listen()` so this listener ONLY receives events emitted
/// by JS running inside the Rendered webview. A compromised Background
/// webview cannot emit on `rendered-ipc-message` and have it processed here.
pub fn register_rendered_listener(webview: &WebviewWindow) {
    let rendered_service = RenderedTopicService::default();
    let app_handle = webview.app_handle().clone();

    webview.listen(config::RENDERED_IPC_MESSAGE, move |event| {
        let payload_str = event.payload();
        if let Some(result) = parse_ipc_payload(payload_str) {
            match result {
                Ok(ipc) => {
                    let state = app_handle.state::<AppState>();
                    rendered_service.handle(&app_handle, &state, ipc);
                }
                Err(parse_error) => {
                    error!("[IPC] Failed to parse rendered message: {} — payload: {}", parse_error, payload_str);
                }
            }
        }
    });

    debug!("[IPC] Rendered listener registered (scoped to webview)");
}

/// Register the IPC listener on the Background webview.
///
/// Uses `webview.listen()` so this listener ONLY receives events emitted
/// by JS running inside the Background webview. A compromised Rendered
/// webview cannot emit on `background-ipc-message` and have it processed here.
pub fn register_background_listener(webview: &WebviewWindow) {
    let background_service = BackgroundTopicService;
    let app_handle = webview.app_handle().clone();

    webview.listen(config::BACKGROUND_IPC_MESSAGE, move |event| {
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

    debug!("[IPC] Background listener registered (scoped to webview)");
}

/// Parse a raw JSON string into an IpcMessage.
/// Returns `None` for null/empty payloads (JS emits without data), `Some(Result)` otherwise.
pub fn parse_ipc_payload(payload: &str) -> Option<Result<IpcMessage, serde_json::Error>> {
    let trimmed = payload.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return None;
    }
    Some(serde_json::from_str::<IpcMessage>(trimmed))
}
