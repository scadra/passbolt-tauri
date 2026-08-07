# Navigation Guards

Navigation guards intercept every URL change before the webview loads it. They are the layer that enforces origin confinement at the navigation level — independent of CSP, capabilities, and the isolation hook.

Source: `src-tauri/src/services/navigation_service.rs`

---

## Why navigation guards exist

CSP prevents scripts from fetching external resources. But CSP does not prevent the webview itself from navigating to a different origin. Without navigation guards, a compromised script could call `window.location.href = "https://attacker.com"` and the webview would load that page — outside the CSP, outside the custom protocol, with no isolation.

The guards are wired at the builder level via `on_navigation`, which runs synchronously before any HTTP request is made:

```rust
.on_navigation(move |url| {
    navigation_service::rendered_navigation_starting(&app, url)
})
```

Returning `false` cancels the navigation entirely. The webview does not load the URL, does not make a network request, does not update its location.

---

## Rendered webview guard

```rust
pub fn rendered_navigation_starting(app: &AppHandle, url: &tauri::Url) -> bool
```

**Default rule: allow only the webview's own origin.**

```rust
let rendered_origin = webview_service::build_origin(&state.navigation.get_rendered_uuid());
if url_str.starts_with(&rendered_origin) {
    return true;  // Own origin — allowed
}
// Everything else is external — proceed to checks below
```

The origin is `passbolt://{uuid}.passbolt.localhost/` (macOS) or `https://passbolt.{uuid}.passbolt.localhost/` (Windows), generated once at startup with a random UUID. No other webview and no external URL shares this origin.

**Exception: MFA flow**

During MFA, the Rendered webview must navigate to the server's MFA page (e.g. `https://cloud.passbolt.com/mfa/verify/totp`). The `mfa_active` flag enables a time-limited exception:

```rust
if state.navigation.is_mfa_active() {
    if let Some(domain) = state.navigation.get_trusted_domain() {
        if mfa_service::is_mfa_url(url, &domain) {
            return true;  // MFA URL on trusted domain — allowed
        }
    }
}
```

`mfa_active` is set to `true` just before the MFA navigation and reset to `false` the moment MFA completion is detected. The window is as narrow as possible.

**Session expiry detection**

If the API redirects to `/auth/login` (session expired), the guard detects the path and delegates to `auth_service::handle_session_expiry()` before blocking the navigation:

```rust
if url.path().ends_with("/auth/login") {
    crate::services::auth_service::handle_session_expiry(app, &state);
}
return false;
```

The webview stays where it is; Rust handles the transition to auth mode.

---

## Background webview guard

```rust
pub fn background_navigation_starting(app: &AppHandle, url: &tauri::Url) -> bool
```

Stricter than Rendered: **only the Background's own origin is ever allowed. No exceptions.**

```rust
if url_str.starts_with(&background_origin) {
    return true;
}
log::warn!("[NavigationService] Background blocked: {}", url_str);
false
```

The Background webview holds the private key. There is no scenario — not MFA, not session expiry, not any feature — where the Background should navigate outside its origin. Any attempt is a warning-level log event and a hard block.

---

## New window requests

`window.open()` and `<a target="_blank">` are handled separately via `on_new_window`. These are never allowed to create a new webview. The Rendered webview's handler additionally checks a whitelist before opening in the system browser:

```rust
const ALLOWED_EXTERNAL_PREFIXES: &[&str] = &[
    "https://help.passbolt.com/",
    "https://www.passbolt.com/",
];

const ALLOWED_EXTERNAL_EXACT: &[&str] = &[
    "https://en.wikipedia.org/wiki/Phishing",
];
```

Any URL not matching prefix or exact list is silently dropped. The Background webview's `on_new_window` always returns `Deny` with no whitelist — there is no legitimate new-window request from the hidden webview.

---

## What the guard does not cover

Navigation guards run before the page loads. They cannot inspect the content of a page that has already loaded. Content restrictions are handled by CSP. The guard's job is exclusively: should this webview be allowed to change its URL to this destination?

---

## Interaction with other layers

| Layer | What it covers |
|---|---|
| Navigation guard | Which URLs the webview can navigate to |
| CSP `connect-src` | Which URLs scripts inside the page can fetch |
| Capabilities `opener:allow-open-url` | Which URLs can be opened in the system browser |
| Isolation hook | Which Tauri commands JS can call |

All four are independent. A URL blocked by the navigation guard is not fetched, not opened, not logged by CSP — the navigation never starts.
