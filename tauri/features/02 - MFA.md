MFA is an optional second factor in the login flow, initiated when the server signals it is required after passphrase verification. The Rendered webview navigates to the server's MFA page; completion is detected by the navigation guard when the server redirects back to the domain root.

Sources: `src-tauri/src/services/auth_service.rs`, `src-tauri/src/services/mfa_service.rs`, `src-tauri/src/services/navigation_service.rs`

---

## When it is triggered

During login, after the passphrase is verified, the Background webview calls `loginUserService.isMfaRequired()`. If the server requires MFA, Background emits `passbolt.auth.redirect-to-mfa` instead of the normal `passbolt.auth.after-login`.

See [[01 - Login]] for the login flow up to this branch point.

---

## Flow

```mermaid
sequenceDiagram
    participant RV as Rendered
    participant BG as Background
    participant RS as Rust
    participant API as Server

    BG->>BG: isMfaRequired() == true
    BG->>RS: background-ipc-message (passbolt.auth.redirect-to-mfa, {provider, passphrase})
    RS->>RS: cache passphrase in AuthState
    RS->>RS: inject session cookies into webview
    RS->>RS: set mfa_active = true
    RS->>RV: navigate → https://domain/mfa/verify/{provider}
    RV->>API: GET /mfa/verify/totp (server HTML page)
    Note over RV: User completes MFA on server page
    API-->>RV: 302 → https://domain/
    RV->>RS: on_navigation("https://domain/")
    RS->>RS: has_mfa_completed() == true
    RS->>RS: set mfa_active = false
    RS->>RS: navigate Background → Workspace mode
    RS->>RS: extract MFA cookies from webview (async)
    BG->>RS: background-ipc-message (passbolt.background.is-ready)
    RS->>BG: deliver cached passphrase (passbolt.background.store-passphrase)
    RS->>RV: navigate → Workspace mode
```

---

## Steps

**1. Background detects MFA requirement**

`desktopAuthenticateController.js` calls `loginUserService.isMfaRequired()` after passphrase verification. If MFA is required, it emits `passbolt.auth.redirect-to-mfa` with the passphrase and the MFA provider type (`totp`, `yubikey`, `duo`).

**2. Rust caches passphrase and opens the MFA URL**

`auth_service::require_mfa()` does three things before navigating:
- Stores the passphrase in `AuthState` for the workspace transition (the same 2-hop relay as in the normal login flow — see [[01 - Login]])
- Injects the current session cookies into the Rendered webview via WKWebView's cookie API, so the server recognizes the session on the MFA page
- Sets `mfa_active = true` in `NavigationState` to enable the MFA URL exception in the navigation guard

The Rendered webview is then navigated to:
```
https://{trusted_domain}/mfa/verify/{provider}?redirect=/
```

**3. User completes MFA on the server page**

The Rendered webview loads the server's actual MFA HTML page (not a local one). The navigation guard allows it because `mfa_active` is `true` and the URL matches `/mfa/verify/*` on the trusted domain (see [[05 - Navigation Guards]]).

**4. Navigation guard detects completion**

When MFA succeeds, the server issues a `302 → {domain}/`. The navigation guard intercepts the redirect before the webview follows it:

```rust
if state.navigation.is_mfa_active() {
    if let Some(domain) = state.navigation.get_trusted_domain() {
        if mfa_service::has_mfa_completed(&url_str, &domain) {
            auth_service::handle_mfa_completed(app, &state);
            return false; // block the redirect — workspace transition takes over
        }
    }
}
```

Completion is defined as: the redirect target path is `/` or empty on the trusted domain.

**5. Workspace transition**

`handle_mfa_completed()` runs the same workspace transition as normal login:
- `mfa_active = false` — MFA URL allowlist disabled immediately
- Background navigated to Workspace mode
- MFA session cookies extracted from WKWebView asynchronously and stored in `CookieState`
- Once Background signals ready: passphrase delivered, Rendered navigated to Workspace

---

## IPC topics

| Direction | Topic | Purpose |
|---|---|---|
| Background → Rust | `passbolt.auth.redirect-to-mfa` | MFA required, carries provider + passphrase |

From the workspace transition onwards, topics are identical to [[01 - Login]].

---

## `mfa_active` flag

The flag is the gate that temporarily expands the navigation guard's allowlist. It is set as late as possible (just before the MFA navigation) and cleared as early as possible (on the first redirect to the domain root, before the page loads).

| Event | Value |
|---|---|
| App start / normal login | `false` |
| `require_mfa()` called | `true` |
| MFA completion detected | `false` |

While `true`, the navigation guard allows `{trusted_domain}/mfa/verify/*`. Any other external URL is still blocked.

---

## Mode transition

```
AppMode::Auth → (MFA page, mode unchanged) → AppMode::Workspace
```

The mode stays `Auth` during the entire MFA interaction. It transitions to `Workspace` only after `handle_mfa_completed()` triggers the workspace navigation — the same point as in a normal login.
