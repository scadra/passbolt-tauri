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

## Detection

In `navigation_service::rendered_navigation_starting()`, after confirming the URL is not the webview's own origin:

```rust
if url.path().ends_with("/auth/login") {
    auth_service::handle_session_expiry(app, &state);
}
return false;
```

The navigation is **always blocked** — the webview never loads `/auth/login` from the server. Rust takes control before the redirect completes.

See [[05 - Navigation Guards]] for the full guard logic.

---

## Rust handler

`handle_session_expiry()` calls `logout()` directly:

```rust
pub fn handle_session_expiry(app: &AppHandle, state: &AppState) {
    logout(app, state);
}
```

From this point the flow is identical to [[03 Logout]]:
- `state.cookies.clear()`
- `state.reset_for_navigation()`
- Both webviews navigated to Auth mode
- `passbolt.auth.after-logout` forwarded to Rendered once it is ready

---

## Difference from user-initiated logout

| | User logout | Session expiry |
|---|---|---|
| Initiator | Rendered JS (user clicks) | Navigation guard (server 302) |
| API call | `POST /logout` (explicit) | None — server already invalidated the session |
| Entry point | `background_handlers::handle_logout()` | `auth_service::handle_session_expiry()` |
| Dialog shown | Post-logout screen | "Your session has expired" |

---

## Mode transition

```
AppMode::Workspace → AppMode::Auth
```

Same as user-initiated logout. Both webviews load the Auth bundle; the workspace state is discarded.
