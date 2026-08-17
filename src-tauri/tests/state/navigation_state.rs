use passbolt::state::navigation_state::NavigationState;
use passbolt::state::AppMode;

#[test]
fn test_default_ready_flags_are_false() {
    let state = NavigationState::default();
    assert!(!state.is_background_ready());
    assert!(!state.is_rendered_ready());
    assert!(!state.is_background_page_loaded());
    assert!(!state.is_rendered_page_loaded());
}

#[test]
fn test_set_background_ready() {
    let state = NavigationState::default();
    state.set_background_ready(true);
    assert!(state.is_background_ready());

    state.set_background_ready(false);
    assert!(!state.is_background_ready());
}

#[test]
fn test_set_rendered_ready() {
    let state = NavigationState::default();
    state.set_rendered_ready(true);
    assert!(state.is_rendered_ready());

    state.set_rendered_ready(false);
    assert!(!state.is_rendered_ready());
}
