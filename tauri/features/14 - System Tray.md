A native tray icon keeps the OS process alive when the main window is closed or minimized, and exposes a 380×600 quick-access popup for search-and-copy without restoring the main window. A future iteration will move the clipboard auto-clear timer out of the JS webview into Rust so the 30 s security guarantee holds independently of webview state — that work is tracked as Phase E below.

Source: `src-tauri/src/services/tray_service.rs`, `src-tauri/src/services/webview_service.rs` (`create_tray_popup`), `src-tauri/src/topics/tray_topics.rs`, `src-tauri/src/services/topics/tray_handlers.rs`, tray branches in `src-tauri/src/services/topics/rendered_handlers.rs`.

---

## Why it exists

The Background webview hosts a `chrome.alarms` polyfill backed by plain `setTimeout`/`setInterval` (`apps/background-webview/src/polyfill/alarmPolyfill.js`). Four alarms run continuously when the user is in `Workspace` mode:

| Alarm | Period | Effect when it stops firing |
|---|---|---|
| `AuthSessionCheck` | 60 s | Server-side session expiry not detected — user appears logged in but every API call fails silently. |
| `SessionKeepAlive` | 15 min | Session not refreshed — expires while the user is still around. |
| `CopyToClipboardService` | one-shot ~30 s | **Password stays in the clipboard indefinitely.** Real security bug. |
| `PassphraseStorageFlush` | TTL-driven | Cached passphrase outlives its configured TTL. |

On **Windows**, when the main window is minimized, the OS suspends the parent process within seconds. JS execution stops; alarms freeze. With a tray icon present, Windows treats the app as a persistent background service — the process stays scheduled and JS timers keep ticking at their normal cadence. Confirmed empirically with an earlier WinUI3 PoC of the same desktop client.

---

## Per-OS behavior

| OS | Tray backend | Suspension to fix? | Notes |
|---|---|---|---|
| Windows 10 / 11 | `Shell_NotifyIcon` (Win32) | **Yes — primary motivation** | Native, no extra runtime dep. |
| macOS | `NSStatusItem` (AppKit) | Mild | App Nap throttles CPU but doesn't suspend. Tray helps; bug is much milder. Icon shows in the menu bar (top-right). |
| Linux KDE / XFCE / Cinnamon | StatusNotifierItem (DBus) | No | Linux doesn't suspend on minimize. Tray is purely UX. |
| Linux GNOME (Ubuntu 24.04+, Fedora) | StatusNotifierItem | No | **GNOME removed native tray support since GNOME 3**. Rust code creates the tray successfully but the icon is invisible unless the user has the AppIndicator extension. Documented limitation, not a Tauri bug. |

→ The "alarms die when minimized" fix is **mostly Windows**. macOS and Linux gain UX-only benefits.

---

## Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Visible: app launch
    Visible --> Hidden: close (X) — intercept, hide
    Visible --> Hidden: minimize (Windows only) — intercept, hide
    Visible --> Hidden: minimize (macOS/Linux) — native, no intercept
    Hidden --> Visible: tray menu → Open Passbolt
    Hidden --> Visible: popup "Open Passbolt" button
    Hidden --> [*]: tray menu → Quit
    Visible --> [*]: tray menu → Quit
```

The tray changes the meaning of the close button.

| Action | Old behavior | New behavior |
|---|---|---|
| Close (X) | Process exits | Window hides, process stays alive in tray |
| Minimize (`_`) on Windows | Process suspended after a few seconds | Window is intercepted and hidden instead (no taskbar entry, no suspension) |
| Minimize on macOS/Linux | Native dock/taskbar | Same — only Windows needs the hide-on-minimize substitution |
| Tray icon left-click | n/a | **Toggles the quick-access popup** (positions next to the tray icon, focuses; second click hides) |
| Tray icon right-click | n/a | Opens the tray menu |
| Tray menu | n/a | `Open Passbolt` — separator — `Lock` — separator — `Quit` |
| Tray menu → Open Passbolt | n/a | Unhides + unminimizes + focuses the main rendered window |
| Tray menu → Lock | n/a | `auth_service::logout()` — clears state, transitions to `AppMode::Auth` |
| Tray menu → Quit | n/a | `app.exit(0)` — real process termination |

`window.hide()` keeps the process OS-active without consuming a taskbar slot — the right primitive. `window.minimize()` is what triggers Windows' suspension, so the app never calls it. The tray service is built with `show_menu_on_left_click(false)` so the left-click event is free for the popup toggle.

---

## IPC topics

Defined in `src-tauri/src/topics/tray_topics.rs` via the `define_topics!` macro. Mirror in JS at `apps/rendered-webview/src/topics/trayTopics.js` (must stay in sync — `AllowedTopics` drops anything unknown, so typos fail silently).

### Tray-native topics

| Topic | Direction | Purpose |
|---|---|---|
| `passbolt.tray.is-ready` | Tray → Rust | Popup signals its listener is wired. Rust sets `tray_ready=true`, drains `pending_messages_tray`, and (if BG is already ready) emits `passbolt.background.is-ready` to the popup. |
| `passbolt.tray.show-main-window` | Tray → Rust | Popup-side "Open Passbolt" button. Mirrors the tray-menu Open action: `unminimize()` + `show()` + `set_focus()` on the main rendered window. |
| `passbolt.tray.hide-popup` | Tray → Rust | Popup requests its own hide (alternative to the focus-loss auto-hide). |
| `passbolt.tray.show-popup` | (reserved) | Constant defined for a future programmatic-show trigger; not wired yet. The popup is currently shown only via tray left-click. |
| `passbolt.tray.lock-session` | (reserved) | Constant defined; today the menu `Lock` item calls `auth_service::logout` directly. |

### Browser-extension compatibility topics

`ExtQuickAccess` from `passbolt-styleguide` was built for the browser extension and emits these topics expecting the extension's tabs API. On desktop, Rust intercepts them and routes to `tauri-plugin-opener` or window APIs. They live in `TrayTopics` (rather than the styleguide-side enum) only so `AllowedTopics` whitelists them — see the comment in `src-tauri/src/topics/tray_topics.rs`.

| Topic | Rust-side action |
|---|---|
| `passbolt.tabs.open-website-getting-started-page` | Opens `https://www.passbolt.com/start` via `tauri-plugin-opener`. ExtQuickAccess calls this when the user has no account. |
| `passbolt.tabs.open-trusted-domain` | `show()` + `set_focus()` + `unminimize()` on the main rendered window. Used by ExtQuickAccess for MFA redirects. |
| `passbolt.active-tab.close` | `window.hide()` on the popup. ExtQuickAccess calls this when the user dismisses. |

Each of these handlers also emits a SUCCESS response on the originator's forward channel so the JS-side `port.request()` resolves.

---
