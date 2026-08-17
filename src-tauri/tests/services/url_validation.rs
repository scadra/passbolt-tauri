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
