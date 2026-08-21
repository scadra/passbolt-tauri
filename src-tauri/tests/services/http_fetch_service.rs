use std::collections::HashMap;

use passbolt::services::http_fetch_service::{
    classify_origin, forwardable_headers, harvest_cookies, session_cookie_header, RequestOrigin,
};
use passbolt::state::cookie_state::CookieState;

const TRUSTED: &str = "https://passbolt.example.com";

#[test]
fn test_classify_trusted_domain() {
    assert_eq!(
        classify_origin("https://passbolt.example.com/users/me.json", Some(TRUSTED)),
        Some(RequestOrigin::Trusted)
    );
}

#[test]
fn test_classify_pwnedpasswords() {
    assert_eq!(
        classify_origin("https://api.pwnedpasswords.com/range/5BAA6", Some(TRUSTED)),
        Some(RequestOrigin::PwnedPasswords)
    );
}

#[test]
fn test_classify_pwnedpasswords_without_account() {
    assert_eq!(
        classify_origin("https://api.pwnedpasswords.com/range/5BAA6", None),
        Some(RequestOrigin::PwnedPasswords)
    );
}

#[test]
fn test_classify_unknown_host_is_refused() {
    assert_eq!(classify_origin("https://attacker.example/steal", Some(TRUSTED)), None);
}

#[test]
fn test_classify_lookalike_host_is_refused() {
    assert_eq!(
        classify_origin("https://passbolt.example.com.attacker.example/", Some(TRUSTED)),
        None
    );
}

#[test]
fn test_session_cookies_go_to_the_trusted_domain() {
    let cookies = CookieState::default();
    cookies.set_cookie("passbolt_session", "abc");
    assert_eq!(
        session_cookie_header(RequestOrigin::Trusted, &cookies),
        Some("passbolt_session=abc".to_string())
    );
}

#[test]
fn test_session_cookies_never_go_to_pwnedpasswords() {
    let cookies = CookieState::default();
    cookies.set_cookie("passbolt_session", "abc");
    cookies.set_cookie("csrfToken", "def");
    assert_eq!(session_cookie_header(RequestOrigin::PwnedPasswords, &cookies), None);
}

fn headers(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn test_all_headers_are_forwarded_to_the_trusted_domain() {
    let request_headers = headers(&[("X-CSRF-Token", "token"), ("Accept", "application/json")]);
    assert_eq!(forwardable_headers(RequestOrigin::Trusted, &request_headers).len(), 2);
}

#[test]
fn test_credential_headers_are_not_forwarded_to_pwnedpasswords() {
    let request_headers = headers(&[
        ("X-CSRF-Token", "token"),
        ("Cookie", "passbolt_session=abc"),
        ("Authorization", "Bearer abc"),
        ("Proxy-Authorization", "Basic abc"),
        ("Accept", "text/plain"),
    ]);
    let forwarded = forwardable_headers(RequestOrigin::PwnedPasswords, &request_headers);
    assert_eq!(forwarded.len(), 1);
    assert_eq!(forwarded[0].0, "Accept");
}

#[test]
fn test_cookies_of_the_trusted_domain_are_stored() {
    let cookies = CookieState::default();
    let set_cookie = ["passbolt_session=abc; path=/; HttpOnly", "csrfToken=def; path=/"];
    harvest_cookies(RequestOrigin::Trusted, set_cookie.into_iter(), &cookies);
    assert_eq!(cookies.get_cookie("passbolt_session"), Some("abc".to_string()));
    assert_eq!(cookies.get_cookie("csrfToken"), Some("def".to_string()));
}

#[test]
fn test_cookies_of_pwnedpasswords_are_ignored() {
    let cookies = CookieState::default();
    cookies.set_cookie("passbolt_session", "abc");
    let set_cookie = ["passbolt_session=forged; path=/", "tracker=1"];
    harvest_cookies(RequestOrigin::PwnedPasswords, set_cookie.into_iter(), &cookies);
    assert_eq!(cookies.get_cookie("passbolt_session"), Some("abc".to_string()));
    assert_eq!(cookies.get_cookie("tracker"), None);
}

#[test]
fn test_classify_without_trusted_domain_is_refused() {
    assert_eq!(classify_origin("https://passbolt.example.com/", None), None);
}
