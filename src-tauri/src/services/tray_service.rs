//! System tray — keeps the OS process alive when the main window is hidden,
//! and exposes a small menu (Open / Lock / Quit) plus a left-click shortcut.
//!
//! See `tauri/features/14 - System Tray.md` for the cross-platform rationale
//! (especially the Windows process-suspension fix).

use log::{debug, info, warn};
use tauri::{
    AppHandle, Manager, PhysicalPosition, Rect, WebviewWindow,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

use crate::config;
use crate::error::AppError;
use crate::state::AppState;

/// Vertical gap between the tray icon and the popup, in physical pixels.
const POPUP_GAP_PX: f64 = 10.0;
/// Edge margin for clamping inside the monitor bounds, in physical pixels.
const POPUP_EDGE_MARGIN_PX: f64 = 10.0;

const TRAY_ID: &str = "passbolt-tray";
const MENU_ID_OPEN: &str = "tray_open";
const MENU_ID_LOCK: &str = "tray_lock";
const MENU_ID_QUIT: &str = "tray_quit";
