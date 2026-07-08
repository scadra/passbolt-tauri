use passbolt::models::messaging::AllowedTopics;

/// Topics defined in the 33 topic modules (e.g. `AuthenticationTopics::DESKTOP_AUTHENTICATE`)
/// must be present in the whitelist after `AllowedTopics::new()` aggregates them.
#[test]
fn registered_topics_from_modules_are_allowed() {
    let topics = AllowedTopics::new();

    assert!(topics.is_allowed("passbolt.auth.login"));
    assert!(topics.is_allowed("passbolt.resources.find-details"));
    assert!(topics.is_allowed("passbolt.rbacs.find-me"));
    assert!(topics.is_allowed("passbolt.secret.find-by-resource-id"));
}

/// Native-handled topics (defined in `config.rs`, not in topic modules)
/// are added separately. They must also pass validation because
/// Background emits them directly (e.g. `BACKGROUND_READY`).
#[test]
fn native_topics_from_config_are_allowed() {
    let topics = AllowedTopics::new();

    assert!(topics.is_allowed("passbolt.background.is-ready"));
    assert!(topics.is_allowed("passbolt.rendered.is-ready"));
    assert!(topics.is_allowed("passbolt.background.store-passphrase"));
    assert!(topics.is_allowed("passbolt.background.set-theme"));
    assert!(topics.is_allowed("passbolt.background.download-file"));
}

/// Any topic not in the registry must be rejected.
/// This prevents a compromised script from invoking arbitrary handlers.
#[test]
fn unknown_topics_are_rejected() {
    let topics = AllowedTopics::new();

    assert!(!topics.is_allowed("passbolt.evil.steal-data"));
    assert!(!topics.is_allowed(""));
    assert!(!topics.is_allowed("random-string"));
}

/// What the UI sends keeps passing: business requests, and the three native
/// topics Rendered emits itself.
#[test]
fn rendered_may_send_its_own_topics() {
    let topics = AllowedTopics::new();

    assert!(topics.is_allowed_from_rendered("passbolt.auth.login"));
    assert!(topics.is_allowed_from_rendered("passbolt.resources.find-details"));
    assert!(topics.is_allowed_from_rendered("passbolt.clipboard.copy"));
    assert!(topics.is_allowed_from_rendered("passbolt.rendered.is-ready"));
    assert!(topics.is_allowed_from_rendered("passbolt.rendered.asset-fetch"));
    assert!(topics.is_allowed_from_rendered("passbolt.tab.reload"));
}

/// Rust hands the account and the passphrase to Background with these
/// topics. Rendered must not be able to do it in its place.
#[test]
fn rendered_may_not_pass_for_rust() {
    let topics = AllowedTopics::new();

    assert!(!topics.is_allowed_from_rendered("passbolt.account.set-current"));
    assert!(!topics.is_allowed_from_rendered("passbolt.background.store-passphrase"));
}

/// Background asks Rust for these: a keyring write, a file, a cookie, an
/// HTTP request. Rendered must not be able to ask in its place.
#[test]
fn rendered_may_not_pass_for_background() {
    let topics = AllowedTopics::new();

    assert!(!topics.is_allowed_from_rendered("passbolt.background.save-account"));
    assert!(!topics.is_allowed_from_rendered("passbolt.background.authentication-error"));
    assert!(!topics.is_allowed_from_rendered("passbolt.background.rotate-private-key"));
    assert!(!topics.is_allowed_from_rendered("passbolt.background.download-file"));
    assert!(!topics.is_allowed_from_rendered("passbolt.background.get-cookie"));
    assert!(!topics.is_allowed_from_rendered("passbolt.http.fetch"));
    assert!(!topics.is_allowed_from_rendered("passbolt.auth.after-login"));
    assert!(!topics.is_allowed_from_rendered("passbolt.auth.redirect-to-mfa"));
    assert!(!topics.is_allowed_from_rendered("passbolt.auth.after-logout"));
    assert!(!topics.is_allowed_from_rendered("passbolt.background.localstorage-update"));
}

/// A reserved topic is still a known one: Background and Rust use it.
#[test]
fn reserved_topics_stay_known() {
    let topics = AllowedTopics::new();

    assert!(topics.is_allowed("passbolt.account.set-current"));
    assert!(topics.is_allowed("passbolt.http.fetch"));
}

/// An unknown topic is refused from Rendered as from anywhere.
#[test]
fn rendered_may_not_send_unknown_topics() {
    let topics = AllowedTopics::new();

    assert!(!topics.is_allowed_from_rendered("passbolt.evil.steal-data"));
}
