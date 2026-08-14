use passbolt::models::account_metadata::AccountMetadata;

fn valid_metadata_json() -> String {
    r##"{
        "domain": "https://cloud.passbolt.com",
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "username": "ada@passbolt.com",
        "first_name": "Ada",
        "last_name": "Lovelace",
        "security_token": {
            "code": "ABC",
            "color": "#ff0000",
            "textcolor": "#ffffff"
        },
        "server_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----server",
        "user_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----user"
    }"##.to_string()
}

#[test]
fn deserializes_valid_json() {
    let metadata: AccountMetadata = serde_json::from_str(&valid_metadata_json()).unwrap();

    assert_eq!(metadata.domain, "https://cloud.passbolt.com");
    assert_eq!(metadata.user_id, "550e8400-e29b-41d4-a716-446655440000");
    assert_eq!(metadata.username, "ada@passbolt.com");
    assert_eq!(metadata.first_name, "Ada");
    assert_eq!(metadata.last_name, "Lovelace");
    assert_eq!(metadata.security_token.code, "ABC");
    assert_eq!(metadata.security_token.color, "#ff0000");
    assert_eq!(metadata.security_token.text_color, "#ffffff");
    assert_eq!(metadata.server_public_armored_key, "-----BEGIN PGP PUBLIC KEY BLOCK-----server");
    assert_eq!(metadata.user_public_armored_key, "-----BEGIN PGP PUBLIC KEY BLOCK-----user");
}
