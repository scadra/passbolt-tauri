Session expiry is detected passively by the navigation guard when the API redirects to `/auth/login`. Rust handles the transition without user action — the same logout path is reused.

Source: `src-tauri/src/services/navigation_service.rs`, `src-tauri/src/services/auth_service.rs`

---

## Trigger

The server returns a `302 → /auth/login` on any API request when the session is invalid (token expired, server-side logout, credential rotation). The Rendered webview follows the redirect; before it loads the destination URL, the navigation guard intercepts it.

---

## Flow

```mermaid
sequenceDiagram
    participant RV as Rendered
    participant RS as Rust
    participant API as Server

    RV->>API: GET /api/v2/resources (workspace request)
    API-->>RV: 302 → /auth/login
    RV->>RS: on_navigation("/auth/login")
    RS->>RS: handle_session_expiry() → logout()
    RS->>RS: cookies.clear()
    RS->>RS: navigate both webviews → Auth mode
    RS->>RV: rendered-ipc-forward (passbolt.auth.after-logout)
    RV->>RV: Show "session expired" dialog
```

---
