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

#[test]
fn test_set_background_page_loaded() {
    let state = NavigationState::default();
    state.set_background_page_loaded(true);
    assert!(state.is_background_page_loaded());
}

#[test]
fn test_set_rendered_page_loaded() {
    let state = NavigationState::default();
    state.set_rendered_page_loaded(true);
    assert!(state.is_rendered_page_loaded());
}

#[test]
fn test_reset_ready_flags_clears_all() {
    let state = NavigationState::default();
    state.set_background_ready(true);
    state.set_rendered_ready(true);
    state.set_background_page_loaded(true);
    state.set_rendered_page_loaded(true);
    state.set_mfa_active(true);

    state.reset_ready_flags();

    assert!(!state.is_background_ready());
    assert!(!state.is_rendered_ready());
    assert!(!state.is_background_page_loaded());
    assert!(!state.is_rendered_page_loaded());
    assert!(!state.is_mfa_active());
}

#[test]
fn test_default_mode_is_import() {
    let state = NavigationState::default();
    assert_eq!(state.get_mode(), AppMode::Import);
}

#[test]
fn test_set_mode_to_auth() {
    let state = NavigationState::default();
    state.set_mode(AppMode::Auth);
    assert_eq!(state.get_mode(), AppMode::Auth);
}

#[test]
fn test_set_mode_to_workspace() {
    let state = NavigationState::default();
    state.set_mode(AppMode::Workspace);
    assert_eq!(state.get_mode(), AppMode::Workspace);
}

#[test]
fn test_mode_transitions() {
    let state = NavigationState::default();
    assert_eq!(state.get_mode(), AppMode::Import);

    state.set_mode(AppMode::Auth);
    assert_eq!(state.get_mode(), AppMode::Auth);

    state.set_mode(AppMode::Workspace);
    assert_eq!(state.get_mode(), AppMode::Workspace);

    state.set_mode(AppMode::Import);
    assert_eq!(state.get_mode(), AppMode::Import);
}

#[test]
fn test_default_trusted_domain_is_none() {
    let state = NavigationState::default();
    assert_eq!(state.get_trusted_domain(), None);
}

#[test]
fn test_set_and_get_trusted_domain() {
    let state = NavigationState::default();
    state.set_trusted_domain("https://cloud.passbolt.com".to_string());
    assert_eq!(
        state.get_trusted_domain(),
        Some("https://cloud.passbolt.com".to_string())
    );
}

#[test]
fn test_overwrite_trusted_domain() {
    let state = NavigationState::default();
    state.set_trusted_domain("https://old-domain.com".to_string());
    state.set_trusted_domain("https://new-domain.com".to_string());
    assert_eq!(
        state.get_trusted_domain(),
        Some("https://new-domain.com".to_string())
    );
}

#[test]
fn test_clear_trusted_domain() {
    let state = NavigationState::default();
    state.set_trusted_domain("https://cloud.passbolt.com".to_string());
    state.clear_trusted_domain();
    assert_eq!(state.get_trusted_domain(), None);
}

#[test]
fn test_clear_trusted_domain_when_already_none() {
    let state = NavigationState::default();
    state.clear_trusted_domain();
    assert_eq!(state.get_trusted_domain(), None);
}

#[test]
fn test_default_isolation_schema_is_none() {
    let state = NavigationState::default();
    assert_eq!(state.get_isolation_schema(), None);
}

#[test]
fn test_set_and_get_isolation_schema() {
    let state = NavigationState::default();
    state.set_isolation_schema("isolation-870dae28-abc".to_string());
    assert_eq!(
        state.get_isolation_schema(),
        Some("isolation-870dae28-abc".to_string())
    );
}

#[test]
fn test_uuids_are_populated_by_default() {
    let state = NavigationState::default();
    let background_uuid = state.get_background_uuid();
    let rendered_uuid = state.get_rendered_uuid();

    assert!(!background_uuid.is_empty());
    assert!(!rendered_uuid.is_empty());
    assert_ne!(background_uuid, rendered_uuid);
}

#[test]
fn test_default_mfa_active_is_false() {
    let state = NavigationState::default();
    assert!(!state.is_mfa_active());
}

#[test]
fn test_set_mfa_active() {
    let state = NavigationState::default();
    state.set_mfa_active(true);
    assert!(state.is_mfa_active());

    state.set_mfa_active(false);
    assert!(!state.is_mfa_active());
}
