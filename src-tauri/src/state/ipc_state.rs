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
///
/// A response is delivered only while its request ID is known. Importing a large
/// file, sharing a large folder or updating a large group can take minutes, so
/// the ID is kept well beyond the time an ordinary request takes.
const REQUEST_ID_TTL_SECONDS: u64 = 1800;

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

/// A response someone is waiting for, claimed with `IpcState::claim_response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedResponse {
    /// The webview that emitted the request, where the response goes back to.
    pub origin: WebviewOrigin,
    /// The topic of the request, when it was registered for post-processing.
    pub original_topic: Option<String>,
}

/// IPC request/response correlation state.
///
/// Manages the three collections that coordinate the async IPC protocol:
/// - `request_ids`: one-shot whitelist of requestIds awaiting a response, each tagged with its emitting webview
/// - `pending_requests`: requestId → original topic mapping for response interception
/// - `pending_messages`: buffer for Background→Rendered messages while Rendered boots
/// - `background_request_ids`: requests Background sent to Rendered, awaiting the user's answer
///
/// `request_ids` and `pending_requests` are `RwLock` because the lookup paths
/// (`has_pending_request`, `get_pending_request`) are read-only and called
/// frequently. `pending_messages` and `background_request_ids` stay a `Mutex`
/// because every access mutates — readers would never benefit.
pub struct IpcState {
    request_ids: RwLock<HashMap<String, RequestEntry>>,
    background_request_ids: Mutex<HashMap<String, Instant>>,
    pending_requests: RwLock<HashMap<String, String>>,
    pending_messages: Mutex<Vec<IpcMessage>>,
    pending_messages_tray: Mutex<Vec<IpcMessage>>,
}

impl Default for IpcState {
    fn default() -> Self {
        Self {
            request_ids: RwLock::new(HashMap::new()),
            background_request_ids: Mutex::new(HashMap::new()),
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
        if removed > 0 {
            log::debug!("[IPC] Cleaned up {} expired request IDs + pending requests", removed);
        }
    }

    /// Claim the response to a request, once.
    ///
    /// Consumes the request ID and the topic it was registered with for
    /// post-processing, if any. Returns `None` when nobody is waiting for this
    /// response: an unknown ID, an expired one, or one already answered.
    pub fn claim_response(&self, request_id: &str) -> Option<ClaimedResponse> {
        let origin = self.proceed_request_id(request_id)?;
        let original_topic = self.pending_requests.write().remove(request_id);
        Some(ClaimedResponse { origin, original_topic })
    }

    // --- Requests from Background to Rendered ---

    /// Register a request Background sent to Rendered, such as a passphrase
    /// prompt, so that the answer of Rendered can be delivered once.
    pub fn add_background_request_id(&self, id: &str) {
        let ttl = std::time::Duration::from_secs(REQUEST_ID_TTL_SECONDS);
        let mut request_ids = self.background_request_ids.lock();
        request_ids.retain(|_id, created_at| created_at.elapsed() < ttl);
        request_ids.insert(id.to_string(), Instant::now());
    }

    /// Consume a request Background sent to Rendered (one-shot).
    /// Returns true if it was waiting for an answer.
    pub fn proceed_background_request_id(&self, id: &str) -> bool {
        self.background_request_ids.lock().remove(id).is_some()
    }

    // --- Pending requests (response interception) ---

    /// Register a request for post-processing when its response arrives.
    pub fn add_pending_request(&self, request_id: &str, topic: &str) {
        self.pending_requests
            .write()
            .insert(request_id.to_string(), topic.to_string());
    }

    pub fn has_pending_request(&self, request_id: &str) -> bool {
        self.pending_requests.read().contains_key(request_id)
    }

    /// Retrieve the original topic for a pending request.
    pub fn get_pending_request(&self, request_id: &str) -> Option<String> {
        self.pending_requests.read().get(request_id).cloned()
    }

    pub fn remove_pending_request(&self, request_id: &str) {
        self.pending_requests.write().remove(request_id);
    }

    // --- Pending messages (buffer while Rendered boots) ---

    /// Buffer a message for later delivery to Rendered.
    pub fn push_pending_message(&self, msg: IpcMessage) {
        self.pending_messages.lock().push(msg);
    }

    /// Drain all buffered messages (called when Rendered signals ready).
    pub fn drain_pending_messages(&self) -> Vec<IpcMessage> {
        self.pending_messages.lock().drain(..).collect()
    }

    /// Clear all buffered messages (called on mode transitions).
    pub fn clear_pending_messages(&self) {
        self.pending_messages.lock().clear();
    }

    // --- Pending messages tray (buffer while Tray popup boots) ---

    /// Buffer a message for later delivery to the Tray popup.
    pub fn push_pending_message_tray(&self, msg: IpcMessage) {
        self.pending_messages_tray.lock().push(msg);
    }

    /// Drain all buffered tray messages (called when Tray signals ready).
    pub fn drain_pending_messages_tray(&self) -> Vec<IpcMessage> {
        self.pending_messages_tray.lock().drain(..).collect()
    }

    /// Clear all buffered tray messages (called on mode transitions).
    pub fn clear_pending_messages_tray(&self) {
        self.pending_messages_tray.lock().clear();
    }

    /// Find and remove the first pending request whose topic matches.
    ///
    /// Returns the request ID (the map key), not the topic (the map value),
    /// because the caller already knows the topic — it needs the request ID
    /// to resolve the original Promise on the JS side.
    ///
    /// If multiple entries share the same topic, only the first arbitrary
    /// match is removed (HashMap iteration order is unspecified).
    ///
    /// Two-phase: scan under a short-lived read guard, then re-verify and
    /// remove under the write guard. If the candidate vanished or changed
    /// topic between phases, we re-scan under the write guard (cheap — the
    /// guard is already held) to keep the original "find one matching" semantic.
    pub fn take_pending_request_by_topic(&self, topic: &str) -> Option<String> {
        let candidate_id: String = {
            let map = self.pending_requests.read();
            map.iter()
                .find(|(_, value)| value.as_str() == topic)
                .map(|(request_id, _)| request_id.clone())?
        };

        let mut map = self.pending_requests.write();
        match map.get(&candidate_id) {
            Some(value) if value == topic => {
                map.remove(&candidate_id);
                Some(candidate_id)
            }
            _ => {
                let next = map
                    .iter()
                    .find(|(_, value)| value.as_str() == topic)
                    .map(|(request_id, _)| request_id.clone());
                if let Some(ref id) = next {
                    map.remove(id);
                }
                next
            }
        }
    }
}
