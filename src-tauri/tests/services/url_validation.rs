use passbolt::services::url_validation::is_trusted_origin;

#[test]
fn test_matching_origin() {
    assert!(is_trusted_origin(
        "https://passbolt.example.com/api/users.json",
        "https://passbolt.example.com"
    ));
}

#[test]
fn test_matching_origin_with_trailing_slash() {
    assert!(is_trusted_origin(
        "https://passbolt.example.com/api/users.json",
        "https://passbolt.example.com/"
    ));
}

#[test]
fn test_subdomain_attack_blocked() {
    assert!(!is_trusted_origin(
        "https://passbolt.example.com.attacker.com/api/",
        "https://passbolt.example.com"
    ));
}

#[test]
fn test_scheme_mismatch_blocked() {
    assert!(!is_trusted_origin(
        "http://passbolt.example.com/api/",
        "https://passbolt.example.com"
    ));
}

#[test]
fn test_different_host_blocked() {
    assert!(!is_trusted_origin(
        "https://other-domain.com/api/",
        "https://passbolt.example.com"
    ));
}

#[test]
fn test_malformed_candidate_returns_false() {
    assert!(!is_trusted_origin(
        "not-a-valid-url",
        "https://passbolt.example.com"
    ));
}

#[test]
fn test_malformed_trusted_returns_false() {
    assert!(!is_trusted_origin(
        "https://passbolt.example.com/api/",
        "not-a-valid-url"
    ));
}

#[test]
fn test_empty_strings_return_false() {
    assert!(!is_trusted_origin("", ""));
    assert!(!is_trusted_origin("https://example.com", ""));
    assert!(!is_trusted_origin("", "https://example.com"));
}

#[test]
fn test_pwnedpasswords_origin() {
    assert!(is_trusted_origin(
        "https://api.pwnedpasswords.com/range/5BAA6",
        "https://api.pwnedpasswords.com"
    ));
}

#[test]
fn test_pwnedpasswords_subdomain_attack_blocked() {
    assert!(!is_trusted_origin(
        "https://api.pwnedpasswords.com.evil.com/range/5BAA6",
        "https://api.pwnedpasswords.com"
    ));
}

#[test]
fn test_port_mismatch_blocked() {
    assert!(!is_trusted_origin(
        "https://passbolt.example.com:8443/api/",
        "https://passbolt.example.com"
    ));
}
