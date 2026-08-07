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
