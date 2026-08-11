// Passbolt ~ Open source password manager for teams
// Copyright (c) Passbolt SA (https://www.passbolt.com)
//
// Licensed under GNU Affero General Public License version 3 of the or any later version.
// For full copyright and license information, please see the LICENSE.txt
// Redistributions of files must retain the above copyright notice.
//
// @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
// @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
// @link          https://www.passbolt.com Passbolt(tm)
// @since         0.1.0

use std::collections::HashMap;
use std::time::Instant;

use crate::utils::sync::{Mutex, RwLock};

use crate::models::ipc_message::IpcMessage;

/// Maximum age of a request ID before it is considered expired and eligible for cleanup.
const REQUEST_ID_TTL_SECONDS: u64 = 300;

/// Which webview originated a `requestId`. Captured at the moment the request
/// is registered (in the rendered/tray topic listener) and looked up later
/// when the matching response comes back from Background — so that the
/// response can be forwarded to the **same** webview that asked for it.
///
/// Without this tag, Background's reply lands on Rust with just a `requestId`
/// (a UUID) and no clue whether it should go to `rendered-ipc-forward` or
/// `tray-ipc-forward`. See `tauri/architecture/04 - IPC Layer.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebviewOrigin {
    Rendered,
    Tray,
}

/// Bookkeeping for an in-flight request: when it was registered (for TTL)
/// and which webview emitted it (for response routing).
#[derive(Debug, Clone, Copy)]
struct RequestEntry {
    created_at: Instant,
    origin: WebviewOrigin,
}

/// IPC request/response correlation state.
///
/// Manages the three collections that coordinate the async IPC protocol:
/// - `request_ids`: one-shot whitelist of requestIds awaiting a response, each tagged with its emitting webview
/// - `pending_requests`: requestId → original topic mapping for response interception
/// - `pending_messages`: buffer for Background→Rendered messages while Rendered boots
///
/// `request_ids` and `pending_requests` are `RwLock` because the lookup paths
/// (`has_pending_request`, `get_pending_request`) are read-only and called
/// frequently. `pending_messages` stays a `Mutex` because every access
/// (`push`/`drain`/`clear`) mutates — readers would never benefit.
pub struct IpcState {
    request_ids: RwLock<HashMap<String, RequestEntry>>,
    pending_requests: RwLock<HashMap<String, String>>,
    pending_messages: Mutex<Vec<IpcMessage>>,
    pending_messages_tray: Mutex<Vec<IpcMessage>>,
}

impl Default for IpcState {
    fn default() -> Self {
        Self {
            request_ids: RwLock::new(HashMap::new()),
            pending_requests: RwLock::new(HashMap::new()),
            pending_messages: Mutex::new(Vec::new()),
            pending_messages_tray: Mutex::new(Vec::new()),
        }
    }
}

impl IpcState {

    // --- Request ID whitelist ---

    /// Register a requestId so the matching response passes validation, tagged
    /// with the webview that emitted it. Also triggers cleanup of expired
    /// request IDs (piggyback approach, no separate timer needed).
    pub fn add_request_id(&self, id: &str, origin: WebviewOrigin) {
        self.cleanup_expired_request_ids();
        self.request_ids.write().insert(
            id.to_string(),
            RequestEntry { created_at: Instant::now(), origin },
        );
    }

    /// Consume a request ID (one-shot). Returns the originating webview if
    /// it was present, `None` otherwise.
    pub fn proceed_request_id(&self, id: &str) -> Option<WebviewOrigin> {
        self.request_ids.write().remove(id).map(|entry| entry.origin)
    }

    /// Remove request IDs older than the TTL.
    /// Called as piggyback on `add_request_id` to prevent leaked IDs from accumulating.
    ///
    /// Two-phase: scan under a short-lived read guard, then re-validate and
    /// remove under the write guards. The read guard MUST be released before
    /// acquiring the write guards (no upgrade path on `RwLock`). The re-check
    /// per ID under the write guard absorbs the TOCTOU window — at worst we
    /// skip an entry that was rewritten between the two phases.
    fn cleanup_expired_request_ids(&self) {
        let ttl = std::time::Duration::from_secs(REQUEST_ID_TTL_SECONDS);

        let expired: Vec<String> = {
            let request_ids = self.request_ids.read();
            request_ids
                .iter()
                .filter(|(_id, entry)| entry.created_at.elapsed() >= ttl)
                .map(|(id, _)| id.clone())
                .collect()
        };

        if expired.is_empty() {
            return;
        }

        let now = Instant::now();
        let mut removed = 0usize;
        {
            // Lock order: request_ids first, pending_requests second. Keep this
            // ordering consistent across the codebase to avoid deadlocks.
            let mut request_ids = self.request_ids.write();
            let mut pending_requests = self.pending_requests.write();
            for id in &expired {
                let still_expired = request_ids
                    .get(id)
                    .map(|entry| now.duration_since(entry.created_at) >= ttl)
                    .unwrap_or(false);
                if still_expired {
                    request_ids.remove(id);
                    pending_requests.remove(id);
                    removed += 1;
                }
            }
        }
        let original_topic = self.pending_requests.lock().unwrap().remove(request_id);
        Some(ClaimedResponse { original_topic })
    }

    // --- Requests from Background to Rendered ---

    /// Register a request Background sent to Rendered, such as a passphrase
    /// prompt, so that the answer of Rendered can be delivered once.
    pub fn add_background_request_id(&self, id: &str) {
        let ttl = std::time::Duration::from_secs(REQUEST_ID_TTL_SECONDS);
        let mut request_ids = self.background_request_ids.lock().unwrap();
        request_ids.retain(|_id, created_at| created_at.elapsed() < ttl);
        request_ids.insert(id.to_string(), Instant::now());
    }

    /// Consume a request Background sent to Rendered (one-shot).
    /// Returns true if it was waiting for an answer.
    pub fn proceed_background_request_id(&self, id: &str) -> bool {
        self.background_request_ids.lock().unwrap().remove(id).is_some()
    }

    // --- Pending requests (response interception) ---

    /// Register a request for post-processing when its response arrives.
    pub fn add_pending_request(&self, request_id: &str, topic: &str) {
        self.pending_requests
            .lock()
            .unwrap()
            .insert(request_id.to_string(), topic.to_string());
    }

    pub fn has_pending_request(&self, request_id: &str) -> bool {
        self.pending_requests.lock().unwrap().contains_key(request_id)
    }

    /// Retrieve the original topic for a pending request.
    pub fn get_pending_request(&self, request_id: &str) -> Option<String> {
        self.pending_requests.lock().unwrap().get(request_id).cloned()
    }

    pub fn remove_pending_request(&self, request_id: &str) {
        self.pending_requests.lock().unwrap().remove(request_id);
    }

    // --- Pending messages (buffer while Rendered boots) ---

    /// Buffer a message for later delivery to Rendered.
    pub fn push_pending_message(&self, msg: IpcMessage) {
        self.pending_messages.lock().unwrap().push(msg);
    }

    /// Drain all buffered messages (called when Rendered signals ready).
    pub fn drain_pending_messages(&self) -> Vec<IpcMessage> {
        self.pending_messages.lock().unwrap().drain(..).collect()
    }

    /// Clear all buffered messages (called on mode transitions).
    pub fn clear_pending_messages(&self) {
        self.pending_messages.lock().unwrap().clear();
    }

    /// Find and remove the first pending request whose topic matches.
    ///
    /// Returns the request ID (the map key), not the topic (the map value),
    /// because the caller already knows the topic — it needs the request ID
    /// to resolve the original Promise on the JS side.
    ///
    /// If multiple entries share the same topic, only the first arbitrary
    /// match is removed (HashMap iteration order is unspecified).
    pub fn take_pending_request_by_topic(&self, topic: &str) -> Option<String> {
        let mut map = self.pending_requests.lock().unwrap();
        let key = map.iter()
            .find(|(_, value)| value.as_str() == topic)
            .map(|(request_id, _)| request_id.clone())?;
        map.remove(&key);
        Some(key)
    }
}
