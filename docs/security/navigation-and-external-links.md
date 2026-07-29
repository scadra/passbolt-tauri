---
title: Navigation and external links
sidebar_position: 10
---

# Navigation and external links

Learn where each webview may navigate, how the MFA pages of the server are let in, and which links open in the system browser.

## Navigation guards

Each webview is built with an `on_navigation` callback that returns `true` to allow a navigation and `false` to cancel it. Both are in `src-tauri/src/services/navigation_service.rs`.

### Background: its own origin only

`background_navigation_starting` allows a URL only if it starts with the Background origin, `webview_service::build_origin(background_uuid)`, for example `passbolt://<BACKGROUND_UUID>.passbolt.localhost/`. Everything else is refused and logged with `Background blocked`. The origin ends with `/`, so a look-alike host cannot pass the prefix check.

### Rendered: its own origin, then MFA only

`rendered_navigation_starting` decides in this order:

```mermaid
flowchart TD
  A["Rendered navigation to URL"] --> B{"starts with the Rendered origin?"}
  B -- yes --> OK1["Allow"]
  B -- no --> C{"MFA active and URL is an MFA URL of the trusted domain?"}
  C -- no --> D{"path ends with /auth/login?"}
  D -- yes --> L["auth_service::logout, refuse"]
  D -- no --> X["Refuse"]
  C -- yes --> E{"MFA completed: root URL of the trusted domain?"}
  E -- yes --> M["handle_mfa_completed_from_page_load, refuse"]
  E -- no --> OK2["Allow"]
```

- A refused navigation whose path ends with `/auth/login` means the server ended the session: Rust logs the user out.
- External URLs are allowed only while `NavigationState::mfa_active` is true, and only if `mfa_service::is_mfa_url` accepts them.

## The MFA exception

When Background reports `passbolt.auth.redirect-to-mfa`, `auth_service::require_mfa`:

1. caches the passphrase and marks the account as signed in;
2. copies the session cookies into the Rendered webview with `inject_cookies_into_webview`;
3. sets `mfa_active` to true;
4. navigates the Rendered webview to `mfa_service::build_mfa_url`: `DOMAIN/mfa/verify/PROVIDER?redirect=/`.

The Rendered webview then shows the server's own MFA page, under the server's own CSP.

| Function | Accepts |
|---|---|
| `mfa_service::is_mfa_url` | A URL on the trusted origin (`is_trusted_origin`) whose path starts with `/mfa/verify/`, or the completion URL |
| `mfa_service::has_mfa_completed` | A URL on the trusted origin whose path is `/` or empty |

When the server redirects to its root, the guard refuses that navigation and calls `handle_mfa_completed_from_page_load`. The same function also runs from `on_page_load(Finished)` if the root page loads. It sets `mfa_active` to false, navigates Background to the workspace, and copies the cookies back into `CookieState` on an async task. The Rendered webview goes to the workspace when Background is ready (see [Secrets lifecycle](secrets-lifecycle.md)). `NavigationState::reset_ready_flags`, called on every mode change, also sets `mfa_active` to false.
