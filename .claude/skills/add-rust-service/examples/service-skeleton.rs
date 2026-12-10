//! Example service — replace with the actual domain summary.
//!
//! Owns: <what state, if any>.
//! Triggered by: <which IPC topic(s) or call site>.

use log::{info, warn};
use tauri::AppHandle;

use crate::error::AppError;
use crate::state::AppState;

/// Public entry point. Returns `Result<…, AppError>` so callers can `?`.
pub fn do_thing(
    app: &AppHandle,
    state: &AppState,
    payload: &serde_json::Value,
) -> Result<(), AppError> {
    info!("[ExampleService] do_thing");

    // Read shared state under a short-lived guard, then drop before any heavy work.
    let snapshot = {
        let guard = state.example.read();
        guard.clone()
    };

    // Optional values: no unwrap/expect — log and bail.
    let Some(value) = payload.get("value").and_then(|node| node.as_str()) else {
        warn!("[ExampleService] missing `value` in payload");
        return Ok(());
    };

    // Mutate state under a write guard; never .await while holding it.
    state.example.write().push(value.to_string());

    let _ = (app, snapshot);
    Ok(())
}
