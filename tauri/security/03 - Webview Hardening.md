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
