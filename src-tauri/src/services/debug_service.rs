// Passbolt ~ Open source password manager for teams
// Copyright (c) Passbolt SA (https://www.passbolt.com)
//
// Licensed under GNU Affero General Public License version 3 of the or any later version.
// For full copyright and license information, please see the LICENSE.txt
// Redistributions of files must retain the above copyright notice.
//
// @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
// @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
// @link          https://www.passbolt.com Passbolt(tm)
// @since         0.1.0

//! Debug service — centralizes all debug-only behavior (logging, DevTools).
//!
//! In release builds:
//! - `init_logger()` is a no-op (no env_logger initialization)
//! - `open_devtools()` is a no-op

/// Initialize the logging framework (env_logger).
/// Only active in debug builds — release builds have no logger,
/// so all `log::info!()`, `log::debug!()` etc. become no-ops.
pub fn init_logger() {
    #[cfg(debug_assertions)]
    env_logger::init();
}

/// Returns true in debug builds, false in release.
/// Useful for builder patterns: `.devtools(is_debug())`.
pub const fn is_debug() -> bool {
    cfg!(debug_assertions)
}

/// Open DevTools on a webview window. No-op in release builds.
pub fn open_devtools(window: &tauri::WebviewWindow) {
    if cfg!(debug_assertions) {
        window.open_devtools();
    }
}

/// Print a message to stderr in debug builds. No-op in release.
/// Used at call sites that need raw, low-overhead tracing not routed through
/// `log` (e.g. lock-acquisition instrumentation where a logger could itself
/// take the lock we're trying to observe).
pub fn trace_debug(message: &str) {
    if cfg!(debug_assertions) {
        eprintln!("{}", message);
    }
}

/// Tag-and-thread page-lock tracer kept since the macOS main-thread freeze
/// investigation. No-op in release.
pub fn trace_page_lock(label: &str) {
    if cfg!(debug_assertions) {
        eprintln!("[PL_LOCK] {} thread={:?}", label, std::thread::current().id());
    }
}
