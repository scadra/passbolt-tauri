use passbolt::state::cookie_state::CookieState;

#[test]
fn test_set_and_get_cookie() {
    let state = CookieState::default();
    state.set_cookie("csrfToken", "abc123");
    assert_eq!(state.get_cookie("csrfToken"), Some("abc123".to_string()));
}

#[test]
fn test_get_nonexistent_cookie_returns_none() {
    let state = CookieState::default();
    assert_eq!(state.get_cookie("does_not_exist"), None);
}

#[test]
fn test_overwrite_cookie() {
    let state = CookieState::default();
    state.set_cookie("session", "old_value");
    state.set_cookie("session", "new_value");
    assert_eq!(state.get_cookie("session"), Some("new_value".to_string()));
}

#[test]
fn test_get_all_cookies() {
    let state = CookieState::default();
    state.set_cookie("csrf", "token1");
    state.set_cookie("session", "token2");

    let all = state.get_all_cookies();
    assert_eq!(all.len(), 2);
    assert!(all.contains(&("csrf".to_string(), "token1".to_string())));
    assert!(all.contains(&("session".to_string(), "token2".to_string())));
}

#[test]
fn test_to_cookie_header_format() {
    let state = CookieState::default();
    state.set_cookie("csrf", "abc");
    state.set_cookie("session", "xyz");

    let header = state.to_cookie_header().expect("should produce a header");
    assert!(header.contains("csrf=abc"));
    assert!(header.contains("session=xyz"));
    assert!(header.contains("; "));
}

#[test]
fn test_to_cookie_header_empty_returns_none() {
    let state = CookieState::default();
    assert_eq!(state.to_cookie_header(), None);
}

#[test]
fn test_clear_removes_all_cookies() {
    let state = CookieState::default();
    state.set_cookie("csrf", "token");
    state.set_cookie("session", "val");
    state.clear();

    assert_eq!(state.get_cookie("csrf"), None);
    assert_eq!(state.get_cookie("session"), None);
    assert!(state.get_all_cookies().is_empty());
    assert_eq!(state.to_cookie_header(), None);
}

#[test]
fn test_clone_shares_state() {
    let state = CookieState::default();
    let cloned = state.clone();

    state.set_cookie("csrf", "original");
    assert_eq!(cloned.get_cookie("csrf"), Some("original".to_string()));

    cloned.set_cookie("session", "from_clone");
    assert_eq!(state.get_cookie("session"), Some("from_clone".to_string()));
}
