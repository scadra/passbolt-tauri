Logout is initiated by the Rendered webview and orchestrated by Rust. It clears session state and navigates both webviews back to Auth mode.

Source: `src-tauri/src/services/auth_service.rs`

---

## Flow

```mermaid
sequenceDiagram
    participant RV as Rendered
    participant BG as Background
    participant RS as Rust
    participant API as Server

    RV->>BG: passbolt.auth.logout
    BG->>API: POST /logout
    API-->>BG: 200 (session invalidated)
    BG->>RS: background-ipc-message (passbolt.auth.after-logout)
    RS->>RS: cookies.clear()
    RS->>RS: navigate both webviews → Auth mode
    RS->>RV: rendered-ipc-forward (passbolt.auth.after-logout)
    RV->>RV: Show post-logout screen
```

---
