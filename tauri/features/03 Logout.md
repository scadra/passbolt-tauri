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

## Steps

**1. User initiates logout (Rendered)**

The logout button in the workspace UI emits `passbolt.auth.logout` to Background.

**2. Background calls the API**

`authLogoutController.js` sends `POST /logout` to the server. The server invalidates the server-side session and expires the session cookie via `Set-Cookie` response headers.

**3. Background notifies Rust**

Background emits `passbolt.auth.after-logout` on `background-ipc-message`.

**4. Rust clears session state**

`auth_service::logout()` is called from `handle_logout()` in `background_handlers.rs`:
- `state.cookies.clear()` — wipes the in-memory session cookie jar
- `state.reset_for_navigation()` — clears pending IPC message buffer and ready flags

**5. Rust navigates both webviews to Auth mode**

`redirect_to_auth()` sets `AppMode::Auth` and calls `navigate_both_webviews()`. Both webviews load their Auth bundle.

**6. Rust forwards `after-logout` to Rendered**

The `passbolt.auth.after-logout` message is buffered until Rendered signals ready, then forwarded. The UI shows the post-logout screen.

---
