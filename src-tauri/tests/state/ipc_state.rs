use passbolt::models::ipc_message::IpcMessage;
use passbolt::state::ipc_state::{IpcState, WebviewOrigin};

#[test]
fn test_add_and_proceed_request_id() {
    let state = IpcState::default();
    state.add_request_id("req-001", WebviewOrigin::Rendered);

    assert_eq!(state.proceed_request_id("req-001"), Some(WebviewOrigin::Rendered));
}

#[test]
fn test_proceed_request_id_is_one_shot() {
    let state = IpcState::default();
    state.add_request_id("req-002", WebviewOrigin::Rendered);

    assert_eq!(state.proceed_request_id("req-002"), Some(WebviewOrigin::Rendered));
    assert_eq!(state.proceed_request_id("req-002"), None);
}

#[test]
fn test_proceed_unknown_request_id_returns_none() {
    let state = IpcState::default();
    assert_eq!(state.proceed_request_id("never-registered"), None);
}

#[test]
fn test_multiple_request_ids_are_independent() {
    let state = IpcState::default();
    state.add_request_id("req-a", WebviewOrigin::Rendered);
    state.add_request_id("req-b", WebviewOrigin::Tray);

    assert_eq!(state.proceed_request_id("req-a"), Some(WebviewOrigin::Rendered));
    assert_eq!(state.proceed_request_id("req-b"), Some(WebviewOrigin::Tray));
}

#[test]
fn test_origin_is_preserved_per_request() {
    let state = IpcState::default();
    state.add_request_id("from-tray", WebviewOrigin::Tray);
    state.add_request_id("from-rendered", WebviewOrigin::Rendered);

    assert_eq!(state.proceed_request_id("from-tray"), Some(WebviewOrigin::Tray));
    assert_eq!(state.proceed_request_id("from-rendered"), Some(WebviewOrigin::Rendered));
}

#[test]
fn test_add_and_get_pending_request() {
    let state = IpcState::default();
    state.add_pending_request("req-100", "passbolt.resources.find-all");

    assert!(state.has_pending_request("req-100"));
    assert_eq!(
        state.get_pending_request("req-100"),
        Some("passbolt.resources.find-all".to_string())
    );
}

#[test]
fn test_remove_pending_request() {
    let state = IpcState::default();
    state.add_pending_request("req-200", "passbolt.auth.verify");

    state.remove_pending_request("req-200");
    assert!(!state.has_pending_request("req-200"));
    assert_eq!(state.get_pending_request("req-200"), None);
}

#[test]
fn test_has_pending_request_returns_false_for_unknown() {
    let state = IpcState::default();
    assert!(!state.has_pending_request("unknown-id"));
}

#[test]
fn test_get_pending_request_returns_none_for_unknown() {
    let state = IpcState::default();
    assert_eq!(state.get_pending_request("unknown-id"), None);
}

#[test]
fn test_take_pending_request_by_topic() {
    let state = IpcState::default();
    state.add_pending_request("req-300", "passbolt.folders.open");

    let taken_id = state.take_pending_request_by_topic("passbolt.folders.open");
    assert_eq!(taken_id, Some("req-300".to_string()));
    assert!(!state.has_pending_request("req-300"));
}
