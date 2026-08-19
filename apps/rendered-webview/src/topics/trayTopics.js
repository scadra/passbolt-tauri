/**
 * Tray IPC topics — JS mirror of `src-tauri/src/topics/tray_topics.rs`.
 * Both files MUST stay in sync; the Rust `AllowedTopics` whitelist drops
 * any unknown topic, so a typo here fails silently. See the rule
 * `.claude/rules/no-magic-ipc-topics.md`.
 */
export const TRAY_SHOW_MAIN_WINDOW = "passbolt.tray.show-main-window";
export const TRAY_LOCK_SESSION = "passbolt.tray.lock-session";
export const TRAY_SHOW_POPUP = "passbolt.tray.show-popup";
export const TRAY_HIDE_POPUP = "passbolt.tray.hide-popup";
