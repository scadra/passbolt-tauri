use passbolt::models::account_metadata::{AccountMetadata, SecurityToken};
use passbolt::models::account_secret::AccountSecret;
use passbolt::state::credential_cache::CredentialCache;
use passbolt::state::AppState;

fn test_metadata() -> AccountMetadata {
    AccountMetadata {
        domain: "https://example.com".into(),
        user_id: "uuid-1".into(),
        username: "ada@example.com".into(),
        first_name: "Ada".into(),
        last_name: "Lovelace".into(),
        security_token: SecurityToken {
            code: "ABC".into(),
            color: "#fff".into(),
            text_color: "#000".into(),
        },
        server_public_armored_key: "server-key".into(),
        user_public_armored_key: "user-key".into(),
        theme: None,
        locale: None,
    }
}

fn test_secret() -> AccountSecret {
    AccountSecret {
        user_id: "uuid-1".into(),
        user_private_armored_key: "-----BEGIN PGP PRIVATE KEY-----\nSENSITIVE\n-----END PGP PRIVATE KEY-----".into(),
    }
}

#[test]
fn get_before_set_returns_none() {
    let state = AppState::new();
    assert!(state.credentials.get_metadata().is_none());
    assert!(state.credentials.get_secret().is_none());
}

#[test]
fn set_then_get_returns_value() {
    let state = AppState::new();
    state.credentials.set_metadata(test_metadata());
    state.credentials.set_secret(test_secret());
    assert_eq!(state.credentials.get_metadata().unwrap().username, "ada@example.com");
    assert_eq!(state.credentials.get_secret().unwrap().user_id, "uuid-1");
}

#[test]
fn clear_resets_both_atomically() {
    let state = AppState::new();
    state.credentials.set_metadata(test_metadata());
    state.credentials.set_secret(test_secret());
    state.credentials.clear();
    assert!(state.credentials.get_metadata().is_none());
    assert!(state.credentials.get_secret().is_none());
}

#[test]
fn set_overwrites_previous() {
    let state = AppState::new();
    state.credentials.set_secret(test_secret());
    let mut new_secret = test_secret();
    new_secret.user_id = "uuid-2".into();
    state.credentials.set_secret(new_secret);
    assert_eq!(state.credentials.get_secret().unwrap().user_id, "uuid-2");
}

#[test]
fn with_secret_accesses_without_clone() {
    let state = AppState::new();
    state.credentials.set_secret(test_secret());
    let user_id = state.credentials.with_secret(|secret| {
        secret.map(|s| s.user_id.clone())
    });
    assert_eq!(user_id.unwrap(), "uuid-1");
}

fn make_test_metadata() -> AccountMetadata {
    AccountMetadata {
        domain: "https://cloud.passbolt.com".to_string(),
        user_id: "user-uuid-001".to_string(),
        username: "ada@passbolt.com".to_string(),
        first_name: "Ada".to_string(),
        last_name: "Lovelace".to_string(),
        security_token: SecurityToken {
            code: "ABC".to_string(),
            color: "#ff5733".to_string(),
            text_color: "#ffffff".to_string(),
        },
        server_public_armored_key: "-----BEGIN PGP PUBLIC KEY BLOCK-----\nserver\n-----END PGP PUBLIC KEY BLOCK-----".to_string(),
        user_public_armored_key: "-----BEGIN PGP PUBLIC KEY BLOCK-----\nuser\n-----END PGP PUBLIC KEY BLOCK-----".to_string(),
        theme: None,
        locale: Some("en-UK".to_string()),
    }
}

fn make_test_secret() -> AccountSecret {
    AccountSecret {
        user_id: "user-uuid-001".to_string(),
        user_private_armored_key: "-----BEGIN PGP PRIVATE KEY BLOCK-----\nfake\n-----END PGP PRIVATE KEY BLOCK-----".to_string(),
    }
}

#[test]
fn test_get_metadata_returns_none_by_default() {
    let cache = CredentialCache::default();
    assert!(cache.get_metadata().is_none());
}

#[test]
fn test_set_and_get_metadata() {
    let cache = CredentialCache::default();
    let metadata = make_test_metadata();

    cache.set_metadata(metadata.clone());
    let retrieved = cache.get_metadata().expect("metadata should be present");
    assert_eq!(retrieved, metadata);
}

#[test]
fn test_overwrite_metadata() {
    let cache = CredentialCache::default();
    let original = make_test_metadata();

    cache.set_metadata(original);

    let updated = AccountMetadata {
        username: "betty@passbolt.com".to_string(),
        first_name: "Betty".to_string(),
        ..make_test_metadata()
    };
    cache.set_metadata(updated.clone());

    let retrieved = cache.get_metadata().expect("metadata should be present");
    assert_eq!(retrieved.username, "betty@passbolt.com");
    assert_eq!(retrieved.first_name, "Betty");
}

#[test]
fn test_get_secret_returns_none_by_default() {
    let cache = CredentialCache::default();
    assert!(cache.get_secret().is_none());
}

#[test]
fn test_set_and_get_secret() {
    let cache = CredentialCache::default();
    let secret = make_test_secret();

    cache.set_secret(secret.clone());
    let retrieved = cache.get_secret().expect("secret should be present");
    assert_eq!(retrieved, secret);
}

#[test]
fn test_overwrite_secret() {
    let cache = CredentialCache::default();
    cache.set_secret(make_test_secret());

    let updated_secret = AccountSecret {
        user_id: "user-uuid-002".to_string(),
        user_private_armored_key: "-----BEGIN PGP PRIVATE KEY BLOCK-----\nnew-key\n-----END PGP PRIVATE KEY BLOCK-----".to_string(),
    };
    cache.set_secret(updated_secret.clone());

    let retrieved = cache.get_secret().expect("secret should be present");
    assert_eq!(retrieved.user_id, "user-uuid-002");
}

#[test]
fn test_with_secret_accesses_without_cloning() {
    let cache = CredentialCache::default();
    let secret = make_test_secret();
    cache.set_secret(secret.clone());

    let user_id = cache.with_secret(|maybe_secret| {
        maybe_secret.map(|account_secret| account_secret.user_id.clone())
    });
    assert_eq!(user_id, Some("user-uuid-001".to_string()));
}

#[test]
fn test_with_secret_returns_none_when_empty() {
    let cache = CredentialCache::default();
    let result = cache.with_secret(|maybe_secret| maybe_secret.is_some());
    assert!(!result);
}

#[test]
fn test_clear_removes_both_metadata_and_secret() {
    let cache = CredentialCache::default();
    cache.set_metadata(make_test_metadata());
    cache.set_secret(make_test_secret());

    cache.clear();

    assert!(cache.get_metadata().is_none());
    assert!(cache.get_secret().is_none());
}

#[test]
fn test_clear_on_empty_cache_is_safe() {
    let cache = CredentialCache::default();
    cache.clear();
    assert!(cache.get_metadata().is_none());
    assert!(cache.get_secret().is_none());
}

#[test]
fn test_default_and_new_are_equivalent() {
    let from_default = CredentialCache::default();
    let from_new = CredentialCache::new();

    assert!(from_default.get_metadata().is_none());
    assert!(from_default.get_secret().is_none());
    assert!(from_new.get_metadata().is_none());
    assert!(from_new.get_secret().is_none());
}

/// After a rotation, the cache holds the new private key: the next sign-in
/// in the same run must not use the key encrypted with the old passphrase.
#[test]
fn replace_private_key_updates_the_cached_secret() {
    let state = AppState::new();
    state.credentials.set_secret(test_secret());

    assert!(state.credentials.replace_private_key("rotated-key"));

    let secret = state.credentials.get_secret().unwrap();
    assert_eq!(secret.user_private_armored_key, "rotated-key");
    assert_eq!(secret.user_id, "uuid-1");
}

/// With nothing cached there is nothing to replace: the key is read from
/// the keyring the next time it is needed.
#[test]
fn replace_private_key_without_a_cached_secret_changes_nothing() {
    let state = AppState::new();

    assert!(!state.credentials.replace_private_key("rotated-key"));
    assert!(state.credentials.get_secret().is_none());
}
