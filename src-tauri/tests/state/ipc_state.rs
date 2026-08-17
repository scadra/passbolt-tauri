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
