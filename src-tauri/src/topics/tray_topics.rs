define_topics!(TrayTopics {
    SHOW_MAIN_WINDOW => "passbolt.tray.show-main-window",
    LOCK_SESSION => "passbolt.tray.lock-session",
    SHOW_POPUP => "passbolt.tray.show-popup",
    HIDE_POPUP => "passbolt.tray.hide-popup",
    IS_READY => "passbolt.tray.is-ready",
    // Browser-extension compat — `ExtQuickAccess` (passbolt-styleguide) calls
    // these topics in a real browser to open a new tab / close the popup tab.
    // On desktop we intercept them in `rendered_topic_service` and route to
    // `tauri-plugin-opener` / `window.hide()`. They live here (rather than in
    // the styleguide-side enum) only so `AllowedTopics` accepts them.
    OPEN_GETTING_STARTED => "passbolt.tabs.open-website-getting-started-page",
    OPEN_TRUSTED_DOMAIN => "passbolt.tabs.open-trusted-domain",
    ACTIVE_TAB_CLOSE => "passbolt.active-tab.close",
});
