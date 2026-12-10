// src-tauri/src/topics/authentication_topics.rs
// Excerpt — every topic constant is declared here, never inlined.

define_topics!(AuthenticationTopics {
    VERIFY_PASSPHRASE => "passbolt.auth.verify-passphrase",
    DESKTOP_AUTHENTICATE => "passbolt.auth.login",
    AFTER_LOGIN => "passbolt.auth.after-login",
    LOG_OUT => "passbolt.auth.logout",
    // Add new constants on a new line, kebab-case verb after the area.
});
