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

## IPC channel architecture

Three independent Tauri event channels, one per webview, each with exactly one global Rust listener:

| Channel pair | Webview |
|---|---|
| `rendered-ipc-message` / `rendered-ipc-forward` | Main rendered UI |
| `background-ipc-message` / `background-ipc-forward` | Crypto worker |
| `tray-ipc-message` / `tray-ipc-forward` | Quick-access popup |

Sharing a channel between Rendered and Tray made every emit fire both listeners — observed in practice as the login controller running twice on stage 2 (HTTP 409). The dedicated tray channel is the fix. See `tauri/architecture/04 - IPC Layer.md` for the full IPC layer model.

Rust side, `IpcState` carries two pending-message queues:

- `pending_messages` — drained when Rendered emits `passbolt.rendered.is-ready`
- `pending_messages_tray` — drained when Tray emits `passbolt.tray.is-ready`

Only `LOCALSTORAGE_UPDATE` / `LOCALSTORAGE_DELETE` / `LOCALSTORAGE_CLEAR` topics are broadcast to **both** Rendered and Tray, so the popup and the main UI share the same `renderedStore` view. All other Background→Rendered traffic stays rendered-only.

When a request originates from the popup, Rust tags its `requestId` with `WebviewOrigin::Tray`. When Background eventually replies, the response is routed back via `tray-ipc-forward` (not `rendered-ipc-forward`) based on that tag. The variants live in `src-tauri/src/state/ipc_state.rs` as `WebviewOrigin::{Rendered, Tray}`.

---

## Quick-access popup

A third Tauri webview, labeled `tray-popup`, that hosts `ExtQuickAccess` from `passbolt-styleguide` — the same React app the browser extension ships. The desktop simply provides the host environment (port + storage polyfills + Tauri webview) so login / home with suggestions / search / browse by favorite, group, tag, owner, recent, shared / resource view / create are all reused without rewriting the UI.

### Window geometry

- **Size:** 380 × 600 logical pixels at boot. Width is fixed at 380 px to match `.quickaccess { width: 38rem }` (10 px root font-size in styleguide CSS). Height starts generous and adjusts at runtime — a `ResizeObserver` inside `ManageQuickAccessMode` emits `passbolt.quickaccess.update-window-height` with the new body height whenever the form switches between login / home / search / view / create. `handle_update_window_height` (in `tray_handlers.rs`) calls `window.set_size(LogicalSize::new(logical_width, height))`. Heights below 1.0 are ignored (ResizeObserver fires with 0 during teardown).
- **Position at creation:** forced to `(0, 0)` on the primary monitor as a workaround for a macOS `tao` initial-position bug. Real positioning happens on tray-icon click via `position_window_under_tray`.

### Window flags

```
decorations(false)
resizable(false)
skip_taskbar(true)
always_on_top(true)
visible(false)         // hidden until first tray click
focused(false)         // don't steal focus on creation
devtools(cfg!(debug_assertions))   // DevTools in debug only
```

`webview_security::harden(&window)` is applied (same hardening as the main webviews).

### URL & origin

`passbolt://<tray-uuid>.passbolt.localhost/apps/rendered-webview/index-tray.html` — its own UUID origin, distinct from the rendered webview, served by the same `ProtocolService`. On Windows the scheme is `https://` instead of `passbolt://` (existing per-platform behavior).

### Toggle & positioning logic

Left-click on the tray icon goes through `handle_tray_event` → `toggle_tray_popup`. If visible, hide; if hidden, position and show.

`position_window_under_tray` uses a "smallest-fit" heuristic because the `tray-icon` crate reports the click in **screen-local physical pixels** on macOS (origin at top-left of the source screen) rather than virtual-desktop coordinates. Multiple monitors can both contain a given `click.x` when checked against `monitor.position() + monitor.size()`, so a naive `find` always matches the wider primary. The heuristic: filter monitors whose physical width ≥ `click.x` and pick the smallest — status-bar icons sit near the right edge, so the smallest monitor that still accommodates the click is the source screen.

Vertical placement:
- `click.y > monitor_middle_y` (taskbar at the bottom — Windows/Linux) → popup **above** the icon
- otherwise (menu bar at the top — macOS) → popup **below**

Two constants govern the geometry: `POPUP_GAP_PX = 10.0` (tray ↔ popup gap), `POPUP_EDGE_MARGIN_PX = 10.0` (minimum distance from monitor edge during clamping). The popup is then clamped inside the source monitor's bounds.

### Focus-loss auto-hide

`handle_tray_popup_window_event` listens for `WindowEvent::Focused(false)` and calls `window.hide()`. Disabled in debug builds via `#[cfg(not(debug_assertions))]` so opening DevTools doesn't dismiss the popup.

### Boot handshake

The popup boots independently of the main rendered webview, so it needs its own bilateral readiness handshake with Background:

1. JS creates the IPC channel and awaits `channel.ready` — the inbound listener on `tray-ipc-forward` is now subscribed.
2. JS registers a **one-time** listener for `passbolt.background.is-ready` **before** emitting tray-ready, otherwise the response from Rust (which arrives immediately when BG was already ready) would race past the listener registration.
3. JS emits `passbolt.tray.is-ready`. Rust `handle_tray_ready` sets `tray_ready=true`, drains `pending_messages_tray` to the popup, and — if `is_background_ready()` is already true — emits `passbolt.background.is-ready` back to the tray channel. The reverse case (BG becomes ready *after* the tray) is handled symmetrically in `handle_background_ready`.
4. JS blocks React mount on the `bgReadyPromise`. Mounting before BG's listeners are wired would have `ExtQuickAccess`'s constructor (and the context providers) fire `getAccount()` etc. into a void — the responses never arrive.

### Mode-transition reset

`navigation_state::reset_ready_flags` clears `tray_ready` alongside `rendered_ready` and `background_ready`. `auth_service::redirect_to_workspace` reloads the tray popup on the auth → workspace transition; without the flag reset, the popup's React tree stays frozen on the login screen, and without the reload the popup keeps an outdated `_passbolt_data`.

### Styleguide workarounds

`apps/rendered-webview/index-tray.js` patches three styleguide bugs that surface only on desktop because of cross-webview message ordering and React lifecycle differences:

- **`ResourceViewPage.loadResource` race.** After `passbolt.resources.create` resolves, the popup pushes `/resources/view/:id` and `loadResource` reads the new resource from `renderedStore`. On desktop, BG emits `LOCALSTORAGE_UPDATE` and the SUCCESS response back-to-back but Rust forwards them via separate `tauri::async_runtime::spawn` tasks, so the order at the popup isn't guaranteed. If SUCCESS lands first, `find()` returns undefined, `setState({resource: undefined})` lands, and the next render crashes on `this.state.resource.metadata`. The override skips the bad `setState` and listens for the next `storage` event on `resources` to retry.
- **`ExtQuickAccess.focusSearch` callback-ref bug.** The styleguide sets `this.searchRef = React.createRef()` (a RefObject) but later mounts the Search component with a callback ref `<Search ref={el => this.searchRef = el}>` which overwrites `this.searchRef` with the component instance — or `null` during the brief window between detach and re-attach on parent re-render. The original `focusSearch` blindly does `this.searchRef.current.focus()` and crashes when `this.searchRef === null`. The patch handles all three shapes (null / RefObject / component instance).
- **`TrayErrorBoundary`** wraps the entire `ExtQuickAccess` tree so any other lifecycle exception is caught and surfaced as a small inline error rather than tearing down the whole React tree.

The popup also imports `bootstrapFeature="default"` and `detached={true}`. `detached` tells `ExtQuickAccess` to skip the `passbolt.active-tab.close` round-trip and the "detect current page URL" logic at boot — both browser-tab concepts that don't apply to a desktop window.

---

## Clipboard auto-clear — planned (Phase E)

Today, `src-tauri/src/services/clipboard_service.rs` exposes only `write_from_ipc(ipc)` and `write_to_clipboard(text)` over `arboard`. The 30 s expiry still runs JS-side under `CopyToClipboardService.ALARM_NAME` via the `chrome.alarms` polyfill — i.e. the bug from the table at the top (clipboard never clears when alarms freeze) is *mitigated* by the tray (alarms stay alive on Windows) but not *eliminated*.

Phase E will move the wipe into the parent process:

```rust
// Planned API — not yet implemented.
ClipboardService::write_temporarily(text, Duration::from_secs(30), cancel)
```

`tokio::time::sleep` cancellable by an `Arc<Notify>` — when the user copies something else within the 30 s window, the cancel is triggered and the wipe doesn't run. A `window.__PASSBOLT_DESKTOP__` flag will neutralize `browser.alarms.create(CopyToClipboardService.ALARM_NAME, …)` in the webview to avoid double-clearing.

Why move this even though the tray fixes JS timers? Clipboard erasure is a security guarantee that must hold regardless of webview state — even during the brief window between window-hide and full Chromium throttling, or during an unexpected Background webview crash. A native timer in the parent process is the only place where the 30 s contract is enforceable.

---

## Mode transition

The tray itself doesn't transition modes — it operates orthogonally to `AppMode`. Tray actions can trigger transitions:

- `Lock` → `auth_service::logout()` → `AppMode::Auth`
- `Open Passbolt` → restore the existing `AppMode` window

The popup webview uses a fourth mode, `AppMode::Tray`, defined in `src-tauri/src/state/app_mode.rs`. The mode drives only the bundle URL routing — `build_webview_url` maps `AppMode::Tray` to `apps/rendered-webview/index-tray.html`. The main rendered/background webview pair never loads this mode.

---

## GNOME caveat

On GNOME (Ubuntu 24.04+, Fedora Workstation, etc.), upstream removed the legacy XEmbed system tray and only partially implements StatusNotifierItem. Result: the tray icon **may not render** unless the user installs the [AppIndicator](https://extensions.gnome.org/extension/615/appindicator-support/) extension.

This is a GNOME upstream policy decision, not a Tauri or Passbolt bug. The Rust code calls `TrayIconBuilder::build()` successfully and processes events normally — only the visible icon is missing. In that scenario, close-to-tray still works (the process survives), but clicking the icon to restore (or open the popup) is impossible.

The README ships a one-liner installer hint for the extension; no code workaround.

---

## Code pointers

### Tauri / Rust

| File | Role |
|---|---|
| `src-tauri/Cargo.toml` | Tauri features include `tray-icon`, `image-png`, `image-ico`; `arboard` for clipboard; `tauri-plugin-opener` for external URLs. |
| `src-tauri/src/main.rs` | Calls `tray_service::init` in `.setup()`; calls `webview_service::create_tray_popup` once the tray UUID is allocated. |
| `src-tauri/src/services/tray_service.rs` | Tray icon, menu (Open / Lock / Quit), left-click toggle, multi-monitor positioning (`position_window_under_tray`). |
| `src-tauri/src/services/webview_service.rs` | `create_tray_popup` (380×600, borderless, always-on-top, skip-taskbar, hidden at boot, hardened); window-event handler that intercepts close-requested everywhere and Windows minimize. |
| `src-tauri/src/services/topics/tray_handlers.rs` | `handle_tray_ready` (drains `pending_messages_tray`, relays `background.is-ready`); `handle_update_window_height` (dynamic resize). |
| `src-tauri/src/services/topics/rendered_handlers.rs` | Tray-aware handlers: `handle_tray_show_main_window`, `handle_tray_hide_popup`, `handle_open_getting_started`, `handle_open_trusted_domain`, `handle_active_tab_close`. |
| `src-tauri/src/services/topics/handlers.rs` | `forward_to_tray` and the buffering logic that broadcasts localStorage sync to both rendered and tray. |
| `src-tauri/src/services/rendered_topic_service.rs` | Routes tray-native and browser-extension-compat topics to the handlers above. |
| `src-tauri/src/services/ipc_listener_service.rs` | Registers the three independent IPC listeners (rendered / tray / background). |
| `src-tauri/src/services/clipboard_service.rs` | Today: `write_from_ipc`, `write_to_clipboard` (arboard). Phase E will add `write_temporarily`. |
| `src-tauri/src/state/app_mode.rs` | `AppMode::Tray` variant. |
| `src-tauri/src/state/navigation_state.rs` | `tray_ready`, `tray_uuid`, `set_tray_ready`, `is_tray_ready`. Reset in `reset_ready_flags`. |
| `src-tauri/src/state/ipc_state.rs` | `WebviewOrigin::{Rendered, Tray}`; `push_pending_message_tray`, `drain_pending_messages_tray`. |
| `src-tauri/src/topics/tray_topics.rs` | All 8 topic constants via `define_topics!`. |
| `src-tauri/src/config.rs` | `TRAY_WEBVIEW_LABEL`, `TRAY_IPC_MESSAGE`, `TRAY_IPC_FORWARD`. |
| `src-tauri/src/error.rs` | `AppError::TrayInit` variant. |
| `src-tauri/capabilities/tray-popup.json` | Isolated capability scoped to the `tray-popup` window: event listen/emit, opener defaults, and an external-URL allowlist for `passbolt.com` + `help.passbolt.com`. |

### Rendered webview / JS

| File | Role |
|---|---|
| `apps/rendered-webview/index-tray.js` | Popup bundle bootstrap: dedicated `IPCHandler` on `tray-ipc-*`, boot handshake, styleguide workarounds, mounts `ExtQuickAccess` inside `TrayErrorBoundary` with `detached={true}` and `bootstrapFeature="default"`. |
| `apps/rendered-webview/src/topics/trayTopics.js` | JS mirror of the Rust tray topic constants — must stay in sync with `tray_topics.rs`. |
| `apps/rendered-webview/webpack.config.js` | `rendered-tray` entry plus URL-rewriting rules for styleguide locales/resources. |
