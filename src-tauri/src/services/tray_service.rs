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

/// Build the tray icon, attach the menu, and wire click/menu handlers.
/// Called from `main.rs` `.setup()` before webview creation.
pub fn init(app: &AppHandle) -> Result<(), AppError> {
    let menu = build_menu(app)?;

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| AppError::TrayInit("default window icon missing".into()))?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("Passbolt")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu_event(app, event.id().as_ref()))
        .on_tray_icon_event(handle_tray_event)
        .build(app)
        .map_err(|error| AppError::TrayInit(error.to_string()))?;

    info!("[TrayService] Tray icon initialized (id={})", TRAY_ID);
    Ok(())
}

fn build_menu(app: &AppHandle) -> Result<Menu<tauri::Wry>, AppError> {
    let item_open = MenuItem::with_id(app, MENU_ID_OPEN, "Open Passbolt", true, None::<&str>)?;
    let item_lock = MenuItem::with_id(app, MENU_ID_LOCK, "Lock", true, None::<&str>)?;
    let item_quit = MenuItem::with_id(app, MENU_ID_QUIT, "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[&item_open, &separator, &item_lock, &separator, &item_quit],
    )?;
    Ok(menu)
}

fn handle_menu_event(app: &AppHandle, id: &str) {
    debug!("[TrayService] Menu event: {}", id);
    match id {
        MENU_ID_OPEN => show_main_window(app),
        MENU_ID_LOCK => {
            let state = app.state::<AppState>();
            crate::services::auth_service::logout(app, &state);
        }
        MENU_ID_QUIT => {
            info!("[TrayService] Quit requested from tray menu");
            app.exit(0);
        }
        _ => warn!("[TrayService] Unknown menu id: {}", id),
    }
}

fn handle_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    debug!("[TrayService] tray event: {:?}", event);
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        position,
        rect,
        ..
    } = event
    {
        toggle_tray_popup(tray.app_handle(), position, rect);
    }
}

/// Toggle the popup: show below the tray icon (or above on Windows/Linux),
/// or hide if already visible.
///
/// Critical: identify the target monitor by checking which one *contains the
/// tray click position* — using `window.current_monitor()` is wrong because
/// the popup window's monitor doesn't match the tray icon's monitor on
/// multi-screen.
fn toggle_tray_popup(app: &AppHandle, click: PhysicalPosition<f64>, rect: Rect) {
    let Some(window) = app.get_webview_window(config::TRAY_WEBVIEW_LABEL) else {
        warn!("[TrayService] popup '{}' not found", config::TRAY_WEBVIEW_LABEL);
        return;
    };

    let visible = window.is_visible().unwrap_or(false);
    if visible {
        if let Err(error) = window.hide() {
            warn!("[TrayService] popup hide failed: {}", error);
        }
        return;
    }

    position_window_under_tray(&window, click, rect);

    if let Err(error) = window.show() {
        warn!("[TrayService] popup show failed: {}", error);
        return;
    }
    if let Err(error) = window.set_focus() {
        debug!("[TrayService] popup set_focus: {}", error);
    }
}

/// Position the popup centered below (or above on Windows/Linux) the tray
/// icon, on the same monitor that hosts the icon.
fn position_window_under_tray(
    window: &WebviewWindow,
    click: PhysicalPosition<f64>,
    _rect: Rect,
) {
    let monitors = window.available_monitors().unwrap_or_default();

    // On macOS, `tray-icon` reports the click position in **screen-local
    // physical pixels** (origin top-left of the source screen), not in the
    // global virtual desktop. Two screens can both contain a given click.x
    // when checked against `monitor.position() + monitor.size()`, so a naive
    // `find` always matches the wider primary first. Use a "smallest-fit"
    // heuristic instead: status-bar icons sit near the right edge, so the
    // smallest monitor whose physical width still accommodates `click.x` is
    // the source screen.
    let tray_monitor = monitors
        .iter()
        .filter(|monitor| (monitor.size().width as f64) >= click.x)
        .min_by_key(|monitor| monitor.size().width);

    let Some(monitor) = tray_monitor else {
        debug!(
            "[TrayService] no monitor accommodates click ({}, {}) — skipping reposition",
            click.x, click.y
        );
        return;
    };

    let Ok(window_size) = window.outer_size() else {
        debug!("[TrayService] outer_size unavailable — skipping reposition");
        return;
    };

    let monitor_pos = monitor.position();
    let monitor_size = monitor.size();
    let monitor_left = monitor_pos.x as f64;
    let monitor_top = monitor_pos.y as f64;
    let monitor_right = monitor_left + monitor_size.width as f64;
    let monitor_bottom = monitor_top + monitor_size.height as f64;
    let monitor_middle_y = monitor_top + (monitor_size.height as f64 / 2.0);

    let popup_w = window_size.width as f64;
    let popup_h = window_size.height as f64;

    let mut x = click.x - popup_w / 2.0;
    let mut y = if click.y > monitor_middle_y {
        // Tray at the bottom of the monitor (Windows/Linux taskbar) → above
        click.y - popup_h - POPUP_GAP_PX
    } else {
        // Tray at the top (macOS menu bar) → below
        click.y + POPUP_GAP_PX
    };

    // Clamp inside the monitor that hosts the tray.
    if x < monitor_left {
        x = monitor_left + POPUP_EDGE_MARGIN_PX;
    }
    if x + popup_w > monitor_right {
        x = monitor_right - popup_w - POPUP_EDGE_MARGIN_PX;
    }
    if y < monitor_top {
        y = monitor_top + POPUP_EDGE_MARGIN_PX;
    }
    if y + popup_h > monitor_bottom {
        y = monitor_bottom - popup_h - POPUP_EDGE_MARGIN_PX;
    }

    debug!(
        "[TrayService] click=({}, {}) tray_monitor={:?} pos=({}, {}) size=({}x{}) popup_size=({}x{}) → ({}, {})",
        click.x, click.y,
        monitor.name(),
        monitor_pos.x, monitor_pos.y,
        monitor_size.width, monitor_size.height,
        popup_w, popup_h,
        x, y,
    );

    if let Err(error) = window.set_position(PhysicalPosition::new(x, y)) {
        debug!("[TrayService] set_position failed: {}", error);
    }
}

/// Restore the main rendered webview window: unhide, unminimize, focus.
fn show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(config::RENDERED_WEBVIEW_LABEL) else {
        warn!(
            "[TrayService] Cannot show main window: '{}' not found",
            config::RENDERED_WEBVIEW_LABEL
        );
        return;
    };
    if let Err(error) = window.unminimize() {
        debug!("[TrayService] unminimize: {}", error);
    }
    if let Err(error) = window.show() {
        warn!("[TrayService] window.show() failed: {}", error);
    }
    if let Err(error) = window.set_focus() {
        warn!("[TrayService] window.set_focus() failed: {}", error);
    }
}
