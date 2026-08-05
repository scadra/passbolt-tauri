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
