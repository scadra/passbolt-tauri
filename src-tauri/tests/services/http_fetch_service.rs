use passbolt::services::http_fetch_service::{classify_origin, RequestOrigin};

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
fn test_classify_without_trusted_domain_is_refused() {
    assert_eq!(classify_origin("https://passbolt.example.com/", None), None);
}
