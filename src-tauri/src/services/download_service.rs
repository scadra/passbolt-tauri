//! File download service — decodes a Data URL and saves to ~/Downloads.
//!
//! - No "Save As" dialog — writes directly to the Downloads folder.
//! - Collision handling: `file (1).csv`, `file (2).csv`, etc.

use base64::Engine;
use log::{info, warn};
use std::path::{Path, PathBuf};

use crate::models::download_request::DownloadRequest;
use crate::models::ipc_message::{IpcMessage, unwrap_ipc_array};

/// Handle file download IPC request.
pub fn download_from_ipc(ipc: &IpcMessage) {
    let payload = match ipc.message.as_ref() {
        Some(message) => unwrap_ipc_array(message).clone(),
        None => {
            warn!("[DownloadService] Missing payload");
            return;
        }
    };

    let request: DownloadRequest = match serde_json::from_value(payload) {
        Ok(parsed) => parsed,
        Err(error) => {
            warn!("[DownloadService] Invalid payload: {}", error);
            return;
        }
    };

    download(&request.content, &request.filename);
}

/// Decode a Data URL (`data:mime;base64,XXXX`) and save to ~/Downloads.
pub fn download(content: &str, filename: &str) {
    // Parse data URL: split on first comma to separate header from base64 payload
    let base64_data = match content.split_once(',') {
        Some((_header, data)) => data,
        None => content,
    };

    let bytes = match base64::engine::general_purpose::STANDARD.decode(base64_data) {
        Ok(bytes) => bytes,
        Err(error) => {
            warn!("[DownloadService] Base64 decode failed: {}", error);
            return;
        }
    };

    let downloads_dir = match dirs::download_dir() {
        Some(dir) => dir,
        None => {
            warn!("[DownloadService] Cannot find Downloads folder");
            return;
        }
    };

    let safe_filename = sanitize_filename(filename);
    let target_path = unique_path(&downloads_dir, &safe_filename);

    match std::fs::write(&target_path, &bytes) {
        Ok(_) => info!("[DownloadService] Saved: {} ({} bytes)", target_path.display(), bytes.len()),
        Err(error) => warn!("[DownloadService] Write failed: {}", error),
    }
}

/// Sanitize a filename — extract final path component to prevent traversal attacks.
pub fn sanitize_filename(raw_filename: &str) -> String {
    // Use Path to extract only the final component (handles both / and \ separators)
    let file_component = std::path::Path::new(raw_filename)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("download");

    // Belt-and-suspenders: reject if it still contains path traversal sequences
    let sanitized = file_component.replace("..", "");

    if sanitized.is_empty() || sanitized == "." {
        return "download".to_string();
    }

    sanitized
}

/// Generate a unique file path, appending (1), (2), etc. on collision.
fn unique_path(dir: &Path, filename: &str) -> PathBuf {
    let path = dir.join(filename);
    if !path.exists() {
        return path;
    }

    let stem = Path::new(filename)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(filename);
    let extension = Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str());

    for counter in 1..100 {
        let new_name = match extension {
            Some(ext) => format!("{} ({}).{}", stem, counter, ext),
            None => format!("{} ({})", stem, counter),
        };
        let new_path = dir.join(new_name);
        if !new_path.exists() {
            return new_path;
        }
    }

    path
}
