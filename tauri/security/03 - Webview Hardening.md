# Webview Hardening

Both webviews host third-party JS code the app didn't write (React, openpgp, passbolt-browser-extension). If any of that code — or a compromised dependency — tries to abuse browser-level features, the native layer must block it regardless of what the JS does. This is the purpose of webview hardening: locking down the browser engine itself, not just what scripts can load.

CSP covers sub-resource loads (what can be fetched). Hardening covers browser features (what the engine itself can do). They are complementary layers.

## Creation sequence

```
1. visible(false)   — create the window hidden
2. build()          — attach navigation guards, page load tracking
3. harden()         — apply platform settings (webview_security.rs)
4. show()           — only then make the window visible (Rendered only)
```

This sequence guarantees no frame renders with default browser settings. The Background webview stays hidden permanently.

---

## DevTools

The browser's built-in developer tools give full access to the DOM, JS runtime, network requests, and storage. In a production app they must be unconditionally off.

| Platform | Implementation |
|---|---|
| macOS | `.devtools(false)` on builder |
| Windows | `.devtools(false)` on builder |
| Linux | `.devtools(false)` on builder |

Controlled at the builder level, before the webview is created:

```rust
.devtools(debug_service::is_debug())
```

`is_debug()` returns `true` only in debug builds (`#[cfg(debug_assertions)]`). In release builds, devtools are unconditionally off — there is no runtime way to enable them.

---

## Context menu

The browser's native context menu exposes "Inspect Element", "View Source", "Reload" — all dangerous in a production app. An attacker with XSS could also use it to extract DOM content.

| Platform | Implementation                                            |
| -------- | --------------------------------------------------------- |
| macOS    | ObjC class-level swizzle on `WKContentView` + JS polyfill |
| Windows  | `SetAreDefaultContextMenusEnabled(false)` + JS polyfill   |
| Linux    | JS polyfill only (TODO: native)                           |

### macOS

WKWebView has no settings API for the context menu. The menu originates from `WKContentView`, a private Apple class created lazily when content loads. It is disabled by replacing two Objective-C methods at the **class level** via `objc_getClass` + `class_replaceMethod`:

- `menuForEvent:` → returns `nil` (no menu created)
- `willOpenMenu:withEvent:` → no-op (belt-and-suspenders)

Targeting the class rather than an instance is necessary because `WKContentView` doesn't exist at `harden()` time — it is created after content loads. The class-level replacement covers all current and future instances. Done once via `std::sync::Once` (idempotent, thread-safe).

### Windows

```rust
settings.SetAreDefaultContextMenusEnabled(false)
```

Direct COM setting — simpler than macOS because WebView2 exposes it as a first-class API.

### JS layer (all platforms)

`browserSecurityPolyfill.js` adds a capture-phase `contextmenu` listener on top of the native layer:

```javascript
document.addEventListener('contextmenu', (event) => {
    event.preventDefault();
}, { capture: true });
```

The app's own React context menus still work because their `onContextMenu` handlers fire synchronously and queue the React render before this listener cancels the native event.

---

## Keyboard shortcuts

Without restrictions, the browser engine responds to F5 (reload), Cmd+R, Ctrl+U (view source), etc. A user or injected script could trigger a page reload mid-session or expose source code.

| Platform | Implementation |
|---|---|
| macOS | JS polyfill (no native API) |
| Windows | `SetAreBrowserAcceleratorKeysEnabled(false)` + JS polyfill |
| Linux | JS polyfill only |

### Windows

`SetAreBrowserAcceleratorKeysEnabled(false)` via `ICoreWebView2Settings3`. Blocks all browser-managed keyboard shortcuts at the engine level.

### macOS and Linux

WKWebView and WebKitGTK have no equivalent native API. Blocked in JS via `browserSecurityPolyfill.js`:

```javascript
const BLOCKED_SHORTCUTS = new Set([
    'meta+r', 'ctrl+r',     // Reload
    'meta+u', 'ctrl+u',     // View source
    'meta+f', 'ctrl+f',     // Find
    'meta+p', 'ctrl+p',     // Print
    'ctrl+j',               // Downloads
    ...
]);
const BLOCKED_FKEYS = new Set(['F3', 'F5', 'F10']);

window.addEventListener('keydown', (event) => { ... }, { capture: true });
```

Capture phase ensures the listener runs before any app-level handlers. The polyfill runs in both webviews.

Not blocked: Cmd+C/V/X (clipboard), Cmd+A (select all), Tab (focus navigation) — these are needed by the app.

---

## New windows

A `window.open()` call or `<a target="_blank">` click would open a new browser window outside the app's control — bypassing CSP, navigation guards, and IPC entirely.

| Platform | Implementation |
|---|---|
| macOS | `.on_new_window(Deny)` on builder |
| Windows | `.on_new_window(Deny)` on builder + native COM handler |
| Linux | `.on_new_window(Deny)` on builder |

### All platforms — Tauri builder

```rust
.on_new_window(|_url, _features| tauri::webview::NewWindowResponse::Deny)
```

Fires for both Rendered and Background. The Rendered version additionally calls `navigation_service::handle_new_window_requested()` which can open whitelisted URLs in the system browser (help.passbolt.com, etc.) before returning `Deny`.

### Windows — additional COM handler

```rust
core_webview.add_NewWindowRequested(Box::new(|_sender, args| {
    args.SetHandled(true)?;
    Ok(())
}))
```

Belt-and-suspenders: the Tauri `.on_new_window(Deny)` layer sits above the WebView2 COM event. The COM handler catches any requests that might bypass the wry abstraction.

---

## Script dialogs

`alert()`, `confirm()`, and `prompt()` in JS open native OS dialogs. These could be abused by injected code to block execution or extract user input outside the app's UI.

| Platform | Implementation |
|---|---|
| macOS | Silent drop via WKUIDelegate (by omission) |
| Windows | `SetAreDefaultScriptDialogsEnabled(false)` |
| Linux | TODO |

### Windows

```rust
settings.SetAreDefaultScriptDialogsEnabled(false)
```

Silently suppresses all `alert`/`confirm`/`prompt` calls — they return `undefined`/`false` without any UI.

### macOS

WKWebView routes script dialogs through `WKUIDelegate`. Tauri does not implement the delegate methods, so dialogs are dropped silently by the engine. The behaviour is identical to Windows but enforced by omission rather than an explicit setting.

---

## HTTP requests

Neither webview is allowed to make direct HTTP requests to the API server. This is one of the most critical restrictions in the architecture.

If a webview could reach the network freely, a compromised dependency in the Rendered webview could exfiltrate session tokens, private key material, or password data directly to an attacker's server.

| Layer | Platform | Implementation |
|---|---|---|
| CSP `connect-src` | All | No HTTPS domain in the policy — `fetch()` and XHR to external URLs are blocked by the engine |
| Rust proxy | All | All API calls go through `passbolt.http.fetch` → Rust `reqwest` → IPC response. The webview never holds a raw HTTP connection |
| Host objects | Windows | `SetAreHostObjectsAllowed(false)` — prevents JS from accessing COM host objects that could expose network primitives outside the CSP sandbox |

The Rendered webview's `connect-src` only allows IPC endpoints. The Background webview's `connect-src` is identical — no external HTTPS domain appears in either policy. See [[02 - CSP]] for the full directive breakdown.

---

## Swipe navigation

A two-finger trackpad swipe or touch gesture navigates the webview through its history — taking the app out of a mode (back out of MFA, back to a previous auth step) in ways the state machine doesn't account for.

| Platform | Implementation |
|---|---|
| macOS | `setAllowsBackForwardNavigationGestures(false)` |
| Windows | `SetIsSwipeNavigationEnabled(false)` via `ICoreWebView2Settings6` |
| Linux | TODO |

Windows: guarded with `if let Ok(settings6)` because older WebView2 runtimes may not support this interface version.

---

## Password and general autofill

WebView2 can prompt "Save this password?" and autofill addresses or credit cards into forms. In a password manager this is actively harmful — it leaks credentials into the Edge credential store and bypasses the app's own credential management.

| Platform | Implementation |
|---|---|
| macOS | N/A — WKWebView has no autofill for custom URL schemes |
| Windows | `SetIsPasswordAutosaveEnabled(false)` + `SetIsGeneralAutofillEnabled(false)` via `ICoreWebView2Settings4` |
| Linux | TODO |

---

## Host objects (Windows only)

WebView2 allows the host app to expose COM objects to JS via `AddHostObjectToScript`. If enabled, injected JS could reach any registered COM object — including ones that expose network or filesystem access outside the CSP sandbox.

| Platform | Implementation |
|---|---|
| macOS | N/A — concept does not exist in WKWebView |
| Windows | `SetAreHostObjectsAllowed(false)` |
| Linux | N/A |

The app communicates via IPC events exclusively — there are no COM host objects registered, so this setting has no functional cost.

---

## Linux

`apply_linux_settings()` exists as a stub. The Tauri builder flags (`devtools(false)`, `on_new_window(Deny)`) and the JS polyfill apply cross-platform and provide baseline protection. Native WebKitGTK hardening is not yet implemented.
