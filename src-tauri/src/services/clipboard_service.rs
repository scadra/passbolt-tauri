//! Clipboard service — writes text to the OS clipboard via `arboard`.
//!
//! The secret never touches the Rendered WebView — it goes straight from
//! Background JS -> Rust -> OS clipboard.

use log::{info, warn};

use crate::models::clipboard_request::ClipboardRequest;
use crate::models::ipc_message::{IpcMessage, unwrap_ipc_array};

/// Write clipboard text from IPC message.
pub fn write_from_ipc(ipc: &IpcMessage) {
    let payload = match ipc.message.as_ref() {
        Some(message) => unwrap_ipc_array(message),
        None => {
            warn!("[ClipboardService] Missing payload");
            return;
        }
    };

    let request: ClipboardRequest = match serde_json::from_value(payload.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            warn!("[ClipboardService] Invalid payload");
            return;
        }
    };

    let text = request.text();
    if text.is_empty() {
        warn!("[ClipboardService] Empty text");
        return;
    }

    match write_to_clipboard(text) {
        Ok(()) => info!("[ClipboardService] Clipboard updated ({} chars)", text.len()),
        Err(error) => warn!("[ClipboardService] {}", error),
    }
}

/// Write text to the system clipboard.
pub fn write_to_clipboard(text: &str) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new()
        .map_err(|error| format!("Failed to open clipboard: {}", error))?;

    clipboard.set_text(text)
        .map_err(|error| format!("Failed to write to clipboard: {}", error))
}
