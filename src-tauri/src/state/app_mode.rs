/// Application modes — determines which JS bundle each webview loads.
#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Import,
    Auth,
    Workspace,
    /// Quick-access tray popup. Only used by the dedicated `tray-popup`
    /// webview — the main pair (Rendered/Background) never loads this mode.
    Tray,
}
