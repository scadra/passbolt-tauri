use crate::utils::sync::RwLock;

use super::app_mode::AppMode;

/// Webview readiness and mode tracking.
///
/// Tracks whether each webview has signaled ready, the current application mode,
/// and the trusted domain the app is locked to.
pub struct NavigationState {
    background_ready: RwLock<bool>,
    rendered_ready: RwLock<bool>,
    tray_ready: RwLock<bool>,
    /// WKWebView has finished loading the page (safe to call evaluateJavaScript).
    /// Different from `*_ready` which means the JS app has mounted its listeners.
    background_page_loaded: RwLock<bool>,
    rendered_page_loaded: RwLock<bool>,
    current_mode: RwLock<AppMode>,
    trusted_domain: RwLock<Option<String>>,
    /// Tauri isolation scheme (e.g. `"isolation-870dae28-..."`) for CSP `frame-src`.
    isolation_schema: RwLock<Option<String>>,
    /// Per-webview UUIDs for unique origins in `passbolt://` URLs.
    background_uuid: RwLock<String>,
    rendered_uuid: RwLock<String>,
    /// UUID of the quick-access tray popup webview (separate origin from Rendered).
    tray_uuid: RwLock<String>,
    /// Whether the MFA verification flow is active (Rendered navigated to external domain).
    mfa_active: RwLock<bool>,
    /// An account was imported in this run and has not signed in yet.
    /// Only then may a failed sign-in remove the account from the keyring.
    import_pending: RwLock<bool>,
}

impl Default for NavigationState {
    fn default() -> Self {
        Self {
            background_ready: RwLock::new(false),
            rendered_ready: RwLock::new(false),
            tray_ready: RwLock::new(false),
            background_page_loaded: RwLock::new(false),
            rendered_page_loaded: RwLock::new(false),
            current_mode: RwLock::new(AppMode::Import),
            trusted_domain: RwLock::new(None),
            isolation_schema: RwLock::new(None),
            background_uuid: RwLock::new(uuid::Uuid::new_v4().to_string()),
            rendered_uuid: RwLock::new(uuid::Uuid::new_v4().to_string()),
            tray_uuid: RwLock::new(uuid::Uuid::new_v4().to_string()),
            mfa_active: RwLock::new(false),
            import_pending: RwLock::new(false),
        }
    }
}

impl NavigationState {

    // --- Ready flags ---

    pub fn set_background_ready(&self, ready: bool) {
        *self.background_ready.write() = ready;
    }

    pub fn is_background_ready(&self) -> bool {
        *self.background_ready.read()
    }

    pub fn set_rendered_ready(&self, ready: bool) {
        *self.rendered_ready.write() = ready;
    }

    pub fn is_rendered_ready(&self) -> bool {
        *self.rendered_ready.read()
    }

    pub fn set_tray_ready(&self, ready: bool) {
        *self.tray_ready.write() = ready;
    }

    pub fn is_tray_ready(&self) -> bool {
        *self.tray_ready.read()
    }

    // --- Page loaded flags (WKWebView safe for evaluateJavaScript) ---

    pub fn set_background_page_loaded(&self, loaded: bool) {
        *self.background_page_loaded.write() = loaded;
    }

    pub fn is_background_page_loaded(&self) -> bool {
        *self.background_page_loaded.read()
    }

    pub fn set_rendered_page_loaded(&self, loaded: bool) {
        *self.rendered_page_loaded.write() = loaded;
    }

    pub fn is_rendered_page_loaded(&self) -> bool {
        *self.rendered_page_loaded.read()
    }

    /// Reset all ready and page_loaded flags (called on mode transitions).
    /// `tray_ready` is also reset because `auth_service::redirect_to_workspace`
    /// reloads the tray popup webview on auth → workspace transition so the
    /// popup's React state (frozen on the login screen) gets refreshed and
    /// `ExtQuickAccess` re-mounts to route to the home screen.
    pub fn reset_ready_flags(&self) {
        self.set_background_ready(false);
        self.set_rendered_ready(false);
        self.set_tray_ready(false);
        self.set_background_page_loaded(false);
        self.set_rendered_page_loaded(false);
        self.set_mfa_active(false);
    }

    // --- Mode ---

    pub fn set_mode(&self, mode: AppMode) {
        *self.current_mode.write() = mode;
    }

    pub fn get_mode(&self) -> AppMode {
        self.current_mode.read().clone()
    }

    // --- Trusted domain ---

    pub fn set_trusted_domain(&self, domain: String) {
        *self.trusted_domain.write() = Some(domain);
    }

    pub fn get_trusted_domain(&self) -> Option<String> {
        self.trusted_domain.read().clone()
    }

    pub fn clear_trusted_domain(&self) {
        *self.trusted_domain.write() = None;
    }

    // --- Isolation schema ---

    /// Set the Tauri isolation scheme, captured from `context.pattern()` at startup.
    pub fn set_isolation_schema(&self, schema: String) {
        *self.isolation_schema.write() = Some(schema);
    }

    pub fn get_isolation_schema(&self) -> Option<String> {
        self.isolation_schema.read().clone()
    }

    // --- Webview UUIDs ---

    pub fn get_background_uuid(&self) -> String {
        self.background_uuid.read().clone()
    }

    pub fn get_rendered_uuid(&self) -> String {
        self.rendered_uuid.read().clone()
    }

    pub fn get_tray_uuid(&self) -> String {
        self.tray_uuid.read().clone()
    }

    // --- MFA active ---

    /// Set whether MFA verification flow is active.
    pub fn set_mfa_active(&self, active: bool) {
        *self.mfa_active.write() = active;
    }

    pub fn is_mfa_active(&self) -> bool {
        *self.mfa_active.read()
    }

    // --- Import ---

    pub fn set_import_pending(&self, pending: bool) {
        *self.import_pending.write() = pending;
    }

    pub fn is_import_pending(&self) -> bool {
        *self.import_pending.read()
    }
}
