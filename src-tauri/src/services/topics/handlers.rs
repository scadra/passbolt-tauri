//! Shared helper functions used by both topic services.
//!
//! Messages are only emitted after page load AND JS listener init complete,
//! otherwise buffered and replayed on `RENDERED_READY`.

use log::{info, warn, debug};
use tauri::{AppHandle, Emitter, Manager};

use crate::config;
use crate::models::ipc_message::IpcMessage;
use crate::state::AppState;

// --- Debug instrumentation (compiled out in release) ---

#[cfg(debug_assertions)]
mod diag {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::LazyLock;
    use std::time::Instant;

    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    static SEQ: AtomicU64 = AtomicU64::new(0);

    pub fn ms() -> u128 { START.elapsed().as_millis() }
    pub fn seq() -> u64 { SEQ.fetch_add(1, Ordering::Relaxed) }
    pub fn tid() -> std::thread::ThreadId { std::thread::current().id() }
}

/// Debug-only logging (compiled out in release).
#[cfg(debug_assertions)]
macro_rules! diag_log {
    ($($arg:tt)*) => { eprintln!($($arg)*) };
}

#[cfg(not(debug_assertions))]
macro_rules! diag_log {
    ($($arg:tt)*) => {};
}

// --- Public API ---

/// Emit a response/forward to whichever webview originated a request.
/// See `WebviewOrigin` in `state/ipc_state.rs` and the IPC architecture doc.
pub fn forward_to_origin(
    app: &AppHandle,
    ipc: &IpcMessage,
    origin: crate::state::ipc_state::WebviewOrigin,
) {
    use crate::state::ipc_state::WebviewOrigin;
    match origin {
        WebviewOrigin::Rendered => forward_to_rendered(app, ipc),
        WebviewOrigin::Tray => forward_to_tray(app, ipc),
    }
}

/// Emit to the tray popup webview. Mirrors `forward_to_rendered` but uses the
/// tray channel and label. The tray popup is hidden by default and only shown
/// on tray click — its "page loaded" state is the same readiness signal as
/// the rendered webview (the popup is built on the same React stack), so we
/// piggy-back on `is_rendered_page_loaded()` for buffering.
pub fn forward_to_tray(app: &AppHandle, ipc: &IpcMessage) {
    let _state = app.state::<AppState>();

    debug!(
        "[forward_to_tray] topic={} status={:?} requestId={:?} → label={} event={}",
        ipc.topic, ipc.status, ipc.request_id,
        config::TRAY_WEBVIEW_LABEL, config::TRAY_IPC_FORWARD,
    );

    #[cfg(debug_assertions)]
    let diag_seq = diag::seq();

    diag_log!("[EMIT] #{} >>> tray topic={} thread={:?} t={}ms",
        diag_seq, ipc.topic, diag::tid(), diag::ms());

    let app = app.clone();
    let ipc = ipc.clone();
    tauri::async_runtime::spawn(async move {
        #[cfg(debug_assertions)]
        let t0 = std::time::Instant::now();

        let result = app.emit_to(config::TRAY_WEBVIEW_LABEL, config::TRAY_IPC_FORWARD, &ipc);

        #[cfg(debug_assertions)]
        {
            let dt = t0.elapsed();
            match &result {
                Ok(_) => diag_log!("[EMIT] #{} <<< tray topic={} dt={:?} thread={:?} t={}ms",
                    diag_seq, ipc.topic, dt, diag::tid(), diag::ms()),
                Err(e) => diag_log!("[EMIT] #{} !!! tray topic={} err={} thread={:?} t={}ms",
                    diag_seq, ipc.topic, e, diag::tid(), diag::ms()),
            }
        }
        let _ = result;
    });
}

/// Emit to Rendered (buffers if page not loaded).
pub fn forward_to_rendered(app: &AppHandle, ipc: &IpcMessage) {
    let state = app.state::<AppState>();

    diag_log!("[H_LOCK] >>> is_rv_page_loaded thread={:?} t={}ms", diag::tid(), diag::ms());
    let rv_loaded = state.navigation.is_rendered_page_loaded();
    diag_log!("[H_LOCK] <<< is_rv_page_loaded={} thread={:?} t={}ms", rv_loaded, diag::tid(), diag::ms());

    if !rv_loaded {
        diag_log!("[EMIT] BUFFER (page not loaded) rendered topic={}", ipc.topic);
        state.ipc.push_pending_message(ipc.clone());
        return;
    }

    #[cfg(debug_assertions)]
    let diag_seq = diag::seq();

    diag_log!("[EMIT] #{} >>> rendered topic={} thread={:?} t={}ms",
        diag_seq, ipc.topic, diag::tid(), diag::ms());

    let app = app.clone();
    let ipc = ipc.clone();
    tauri::async_runtime::spawn(async move {
        #[cfg(debug_assertions)]
        let t0 = std::time::Instant::now();

        let result = app.emit_to(config::RENDERED_WEBVIEW_LABEL, config::RENDERED_IPC_FORWARD, &ipc);

        #[cfg(debug_assertions)]
        {
            let dt = t0.elapsed();
            match &result {
                Ok(_) => diag_log!("[EMIT] #{} <<< rendered topic={} dt={:?} thread={:?} t={}ms",
                    diag_seq, ipc.topic, dt, diag::tid(), diag::ms()),
                Err(e) => diag_log!("[EMIT] #{} !!! rendered topic={} err={} thread={:?} t={}ms",
                    diag_seq, ipc.topic, e, diag::tid(), diag::ms()),
            }
        }
        let _ = result;
    });
}

pub fn forward_to_background(app: &AppHandle, ipc: &IpcMessage) {
    let state = app.state::<AppState>();

    diag_log!("[H_LOCK] >>> is_bg_page_loaded thread={:?} t={}ms", diag::tid(), diag::ms());
    let bg_loaded = state.navigation.is_background_page_loaded();
    diag_log!("[H_LOCK] <<< is_bg_page_loaded={} thread={:?} t={}ms", bg_loaded, diag::tid(), diag::ms());

    if !bg_loaded {
        diag_log!("[EMIT] BUFFER (page not loaded) background topic={}", ipc.topic);
        // Background messages during navigation are rare but possible during mode transitions.
        // We don't have a separate buffer for Background — these are dropped with a warning.
        warn!("[IPC] Background page not loaded, dropping: {}", ipc.topic);
        return;
    }

    #[cfg(debug_assertions)]
    let diag_seq = diag::seq();

    diag_log!("[EMIT] #{} >>> background topic={} thread={:?} t={}ms",
        diag_seq, ipc.topic, diag::tid(), diag::ms());

    let app = app.clone();
    let ipc = ipc.clone();
    tauri::async_runtime::spawn(async move {
        #[cfg(debug_assertions)]
        let t0 = std::time::Instant::now();

        let result = app.emit_to(config::BACKGROUND_WEBVIEW_LABEL, config::BACKGROUND_IPC_FORWARD, &ipc);

        #[cfg(debug_assertions)]
        {
            let dt = t0.elapsed();
            match &result {
                Ok(_) => diag_log!("[EMIT] #{} <<< background topic={} dt={:?} thread={:?} t={}ms",
                    diag_seq, ipc.topic, dt, diag::tid(), diag::ms()),
                Err(e) => diag_log!("[EMIT] #{} !!! background topic={} err={} thread={:?} t={}ms",
                    diag_seq, ipc.topic, e, diag::tid(), diag::ms()),
            }
        }
        let _ = result;
    });
}

pub fn buffer_or_forward_to_rendered(app: &AppHandle, state: &AppState, ipc: IpcMessage) {
    let bg_ready = state.navigation.is_background_ready();

    let ipc = remap_topic_for_rendered(ipc);

    if !bg_ready {
        debug!("[IPC] buffer rendered: topic={} bg_ready={}", ipc.topic, bg_ready);
        // localStorage sync must also reach the tray popup — it keeps its own
        // renderedStore Map and sessionStorage, so it needs the same updates
        // as the main rendered webview. Other topics routed through this
        // function (vault writes, after-logout, progress dialogs) stay
        // rendered-only.
        if is_localstorage_sync_topic(&ipc.topic) {
            state.ipc.push_pending_message_tray(ipc.clone());
        }
        state.ipc.push_pending_message(ipc);
        return;
    }

    debug!("[IPC] forward rendered: topic={}", ipc.topic);
    forward_to_rendered(app, &ipc);

    if is_localstorage_sync_topic(&ipc.topic) {
        if state.navigation.is_tray_ready() {
            debug!("[IPC] forward tray: topic={}", ipc.topic);
            forward_to_tray(app, &ipc);
        } else {
            debug!("[IPC] buffer tray: topic={}", ipc.topic);
            state.ipc.push_pending_message_tray(ipc);
        }
    }
}

pub fn is_localstorage_sync_topic(topic: &str) -> bool {
    use crate::topics::locale_storage_topics::LocalStorageTopics;
    topic == LocalStorageTopics::RENDERED_LOCALSTORAGE_UPDATE
        || topic == LocalStorageTopics::RENDERED_LOCALSTORAGE_DELETE
        || topic == LocalStorageTopics::RENDERED_LOCALSTORAGE_CLEAR
}

fn remap_topic_for_rendered(mut ipc: IpcMessage) -> IpcMessage {
    use crate::topics::locale_storage_topics::LocalStorageTopics;

    ipc.topic = match ipc.topic.as_str() {
        t if t == LocalStorageTopics::BACKGROUND_LOCALSTORAGE_UPDATE =>
            LocalStorageTopics::RENDERED_LOCALSTORAGE_UPDATE.to_string(),
        t if t == LocalStorageTopics::BACKGROUND_LOCALSTORAGE_DELETE =>
            LocalStorageTopics::RENDERED_LOCALSTORAGE_DELETE.to_string(),
        t if t == LocalStorageTopics::BACKGROUND_LOCALSTORAGE_CLEAR =>
            LocalStorageTopics::RENDERED_LOCALSTORAGE_CLEAR.to_string(),
        _ => ipc.topic,
    };
    ipc
}

pub fn navigate_webview(app: &AppHandle, label: &str, url: &str) {
    let navigation_url = crate::config::to_navigation_url(url);

    info!("[NAV] {} → {}", label, navigation_url);

    if let Some(window) = app.get_webview_window(label) {
        let parsed: tauri::Url = navigation_url.parse().unwrap();
        match window.navigate(parsed) {
            Ok(_) => info!("[NAV] {} navigation dispatched", label),
            Err(error) => warn!("[NAV] {} navigation failed: {}", label, error),
        }
    } else {
        warn!("[NAV] Webview not found: {}", label);
    }
}
