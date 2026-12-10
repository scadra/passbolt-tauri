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

#[test]
fn optional_fields_default_to_none() {
    let metadata: AccountMetadata = serde_json::from_str(&valid_metadata_json()).unwrap();

    assert!(metadata.theme.is_none());
    assert!(metadata.locale.is_none());
}

#[test]
fn deserializes_with_optional_fields_present() {
    let json_with_optionals = r##"{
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
        "user_public_armored_key": "-----BEGIN PGP PUBLIC KEY BLOCK-----user",
        "theme": "midgar",
        "locale": "en-UK"
    }"##;

    let metadata: AccountMetadata = serde_json::from_str(json_with_optionals).unwrap();

    assert_eq!(metadata.theme, Some("midgar".to_string()));
    assert_eq!(metadata.locale, Some("en-UK".to_string()));
}

#[test]
fn missing_domain_fails() {
    let invalid_json = r##"{
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "username": "ada@passbolt.com",
        "first_name": "Ada",
        "last_name": "Lovelace",
        "security_token": {"code": "ABC", "color": "#ff0000", "textcolor": "#ffffff"},
        "server_public_armored_key": "key",
        "user_public_armored_key": "key"
    }"##;

    let result = serde_json::from_str::<AccountMetadata>(invalid_json);
    assert!(result.is_err());
}

#[test]
fn missing_security_token_fails() {
    let invalid_json = r##"{
        "domain": "https://cloud.passbolt.com",
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "username": "ada@passbolt.com",
        "first_name": "Ada",
        "last_name": "Lovelace",
        "server_public_armored_key": "key",
        "user_public_armored_key": "key"
    }"##;

    let result = serde_json::from_str::<AccountMetadata>(invalid_json);
    assert!(result.is_err());
}

#[test]
fn missing_user_id_fails() {
    let invalid_json = r##"{
        "domain": "https://cloud.passbolt.com",
        "username": "ada@passbolt.com",
        "first_name": "Ada",
        "last_name": "Lovelace",
        "security_token": {"code": "ABC", "color": "#ff0000", "textcolor": "#ffffff"},
        "server_public_armored_key": "key",
        "user_public_armored_key": "key"
    }"##;

    let result = serde_json::from_str::<AccountMetadata>(invalid_json);
    assert!(result.is_err());
}

#[test]
fn extra_fields_are_ignored() {
    let json_with_extras = r##"{
        "domain": "https://cloud.passbolt.com",
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "username": "ada@passbolt.com",
        "first_name": "Ada",
        "last_name": "Lovelace",
        "security_token": {"code": "ABC", "color": "#ff0000", "textcolor": "#ffffff"},
        "server_public_armored_key": "key",
        "user_public_armored_key": "key",
        "unexpected_field": "should be ignored",
        "another_extra": 42
    }"##;

    let result = serde_json::from_str::<AccountMetadata>(json_with_extras);
    assert!(result.is_ok());
}

#[test]
fn serialization_round_trip_preserves_data() {
    let metadata: AccountMetadata = serde_json::from_str(&valid_metadata_json()).unwrap();
    let serialized = serde_json::to_string(&metadata).unwrap();
    let deserialized: AccountMetadata = serde_json::from_str(&serialized).unwrap();

    assert_eq!(metadata, deserialized);
}

#[test]
fn security_token_text_color_alias() {
    let json_with_camel_case = r##"{
        "domain": "https://cloud.passbolt.com",
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "username": "ada@passbolt.com",
        "first_name": "Ada",
        "last_name": "Lovelace",
        "security_token": {
            "code": "ABC",
            "color": "#ff0000",
            "textColor": "#ffffff"
        },
        "server_public_armored_key": "key",
        "user_public_armored_key": "key"
    }"##;

    let metadata: AccountMetadata = serde_json::from_str(json_with_camel_case).unwrap();
    assert_eq!(metadata.security_token.text_color, "#ffffff");
}

#[test]
fn empty_json_object_fails() {
    let result = serde_json::from_str::<AccountMetadata>("{}");
    assert!(result.is_err());
}

#[test]
fn completely_invalid_json_fails() {
    let result = serde_json::from_str::<AccountMetadata>("not json at all");
    assert!(result.is_err());
}
