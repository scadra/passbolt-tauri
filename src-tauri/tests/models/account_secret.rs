use passbolt::models::account_secret::AccountSecret;

/// Debug output must redact the private key field to prevent accidental leakage.
#[test]
fn debug_redacts_private_key() {
    let secret: AccountSecret = serde_json::from_str(r#"{
        "user_id": "test-user-id",
        "user_private_armored_key": "-----BEGIN PGP PRIVATE KEY BLOCK-----\nSECRET_KEY_MATERIAL"
    }"#).unwrap();

    let debug_output = format!("{:?}", secret);
    assert!(debug_output.contains("[REDACTED]"), "Debug output must contain [REDACTED]");
    assert!(!debug_output.contains("SECRET_KEY_MATERIAL"), "Debug output must NOT contain actual key material");
    assert!(debug_output.contains("test-user-id"), "Debug output should still show user_id");
}

/// Debug output still works for the struct name.
#[test]
fn debug_shows_struct_name() {
    let secret: AccountSecret = serde_json::from_str(r#"{
        "user_id": "uid",
        "user_private_armored_key": "key"
    }"#).unwrap();

    let debug_output = format!("{:?}", secret);
    assert!(debug_output.contains("AccountSecret"));
}
