use log::{debug, warn};
use tauri::AppHandle;

use crate::config;
use crate::models::ipc_message::IpcMessage;
use crate::models::messaging::AllowedTopics;
use crate::state::AppState;
use crate::state::ipc_state::WebviewOrigin;
use crate::topics::rbac_topics::RbacTopics;
use crate::topics::folder_topics::FolderTopics;
use crate::topics::secret_topics::SecretTopics;
use crate::topics::progress_topics::ProgressTopics;
use crate::topics::tray_topics::TrayTopics;
use crate::topics::quickaccess_topics::QuickAccessTopics;
use super::topics::{handlers, rendered_handlers as rv, tray_handlers as tr};

/// Validates and routes messages coming **from** the Rendered or Tray
/// webview. The same service is reused for both — they speak the same topic
/// vocabulary. The `origin` parameter on `handle` distinguishes them so that:
///
/// - The `requestId` registry is tagged with the originator (so Background's
///   eventual response routes back to the right webview).
/// - Tray-only intercepts (`tabs.open-*`, `active-tab.close`) reply on the
///   originator's forward channel.
#[derive(Default)]
pub struct RenderedTopicService {
    allowed_topics: AllowedTopics,
}

impl RenderedTopicService {

    pub fn handle(
        &self,
        app: &AppHandle,
        state: &AppState,
        ipc: IpcMessage,
        origin: WebviewOrigin,
    ) {
        // The answer of Rendered to a request of Background (a passphrase prompt,
        // a move strategy): its topic is the request ID. It goes back to
        // Background only if Background is waiting for that answer. Background
        // sends these prompts to Rendered only, so the tray popup may not answer.
        if origin == WebviewOrigin::Rendered
            && is_valid_uuid(&ipc.topic)
            && state.ipc.proceed_background_request_id(&ipc.topic)
        {
            debug!("[RenderedTopic] Answer to a Background request: {}", ipc.topic);
            handlers::forward_to_background(app, &ipc);
            return;
        }

        // Rendered and the tray popup get the same restrictions: a reserved
        // topic is one only Rust or Background may emit.
        if !self.allowed_topics.is_allowed_from_rendered(&ipc.topic) {
            warn!(
                "[RenderedTopic] DROP topic not allowed from Rendered or Tray topic={} origin={:?} requestId={:?}",
                ipc.topic, origin, ipc.request_id
            );
            return;
        }

        if let Some(ref id) = ipc.request_id {
            if !is_valid_uuid(id) {
                warn!("[RenderedTopic] Invalid requestId: {}", id);
                return;
            }
            debug!(
                "[RenderedTopic] register requestId={} origin={:?} (topic={})",
                id, origin, ipc.topic
            );
            state.ipc.add_request_id(id, origin);
        }

        debug!("[RenderedTopic] Processing: {} (origin={:?})", ipc.topic, origin);

        match ipc.topic.as_str() {
            config::RENDERED_READY => {
                debug!("[RenderedTopic] route=rendered_ready");
                rv::handle_rendered_ready(app, state);
            }

            t if t == TrayTopics::IS_READY => {
                debug!("[RenderedTopic] route=tray_ready");
                tr::handle_tray_ready(app, state);
            }

            t if t == QuickAccessTopics::UPDATE_WINDOW_HEIGHT => {
                debug!("[RenderedTopic] route=quickaccess_update_height");
                tr::handle_update_window_height(app, &ipc);
            }

            config::RENDERED_ASSET_FETCH => {
                debug!("[RenderedTopic] route=asset_fetch");
                rv::handle_asset_fetch(app, &ipc, origin);
            }

            config::RENDERED_RELOAD => {
                debug!("[RenderedTopic] route=reload");
                rv::handle_reload(app, state);
            }

            t if t == RbacTopics::FIND_ME => {
                debug!("[RenderedTopic] route=rbac_find_me");
                rv::handle_rbac_request(app, state, ipc);
            }

            t if t == FolderTopics::MOVE_STRATEGY_REQUEST
                || t == SecretTopics::PASSPHRASE_REQUEST
                || t == ProgressTopics::PROGRESSOPENDIALOG
                || t == ProgressTopics::PROGRESSUPDATEGOALS
                || t == ProgressTopics::PROGRESSCLOSEDIALOG
                || t == ProgressTopics::PROGRESSUPDATE =>
            {
                debug!("[RenderedTopic] route=forward_to_background topic={} (special)", ipc.topic);
                handlers::forward_to_background(app, &ipc);
            }

            // Tray popup → Rust direct (don't forward to Background).
            t if t == TrayTopics::SHOW_MAIN_WINDOW => {
                debug!("[RenderedTopic] route=tray_show_main_window");
                rv::handle_tray_show_main_window(app);
            }
            t if t == TrayTopics::HIDE_POPUP => {
                debug!("[RenderedTopic] route=tray_hide_popup");
                rv::handle_tray_hide_popup(app);
            }

            // Browser-extension compat: ExtQuickAccess emits these to open
            // tabs / dismiss the popup. We answer on the originator's forward
            // channel so its `port.request()` promise resolves.
            t if t == TrayTopics::OPEN_GETTING_STARTED => {
                debug!("[RenderedTopic] route=open_getting_started");
                rv::handle_open_getting_started(app, &ipc, origin);
            }
            t if t == TrayTopics::OPEN_TRUSTED_DOMAIN => {
                debug!("[RenderedTopic] route=open_trusted_domain");
                rv::handle_open_trusted_domain(app, state, &ipc, origin);
            }
            t if t == TrayTopics::ACTIVE_TAB_CLOSE => {
                debug!("[RenderedTopic] route=active_tab_close");
                rv::handle_active_tab_close(app, &ipc, origin);
            }

            _ => {
                debug!("[RenderedTopic] route=forward_to_background topic={} (default)", ipc.topic);
                handlers::forward_to_background(app, &ipc);
            }
        }
    }
}

/// Validates that a string is a well-formed UUID (v1-5, lowercase hex).
pub fn is_valid_uuid(id: &str) -> bool {
    let re = regex_lite::Regex::new(
        r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-5][0-9a-f]{3}-[089ab][0-9a-f]{3}-[0-9a-f]{12}$"
    ).unwrap();
    re.is_match(id)
}
