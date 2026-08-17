use passbolt::state::auth_state::AuthState;

#[test]
fn test_take_passphrase_returns_none_when_never_set() {
    let state = AuthState::default();
    assert_eq!(state.take_passphrase(), None);
}

#[test]
fn test_set_and_take_passphrase() {
    let state = AuthState::default();
    state.set_passphrase("correct-horse-battery-staple".to_string());

    let taken = state.take_passphrase();
    assert_eq!(taken, Some("correct-horse-battery-staple".to_string()));
}

#[test]
fn test_take_passphrase_is_single_consume() {
    let state = AuthState::default();
    state.set_passphrase("my-secret-passphrase".to_string());

    let first_take = state.take_passphrase();
    assert!(first_take.is_some());

    let second_take = state.take_passphrase();
    assert_eq!(second_take, None);
}

#[test]
fn test_set_passphrase_overwrites_previous() {
    let state = AuthState::default();
    state.set_passphrase("old-passphrase".to_string());
    state.set_passphrase("new-passphrase".to_string());

    let taken = state.take_passphrase();
    assert_eq!(taken, Some("new-passphrase".to_string()));
}

#[test]
fn test_set_after_take_works() {
    let state = AuthState::default();
    state.set_passphrase("first-passphrase".to_string());

    let first_take = state.take_passphrase();
    assert_eq!(first_take, Some("first-passphrase".to_string()));

    state.set_passphrase("second-passphrase".to_string());

    let second_take = state.take_passphrase();
    assert_eq!(second_take, Some("second-passphrase".to_string()));
}

#[test]
fn test_empty_passphrase_is_valid() {
    let state = AuthState::default();
    state.set_passphrase(String::new());

    let taken = state.take_passphrase();
    assert_eq!(taken, Some(String::new()));
}
