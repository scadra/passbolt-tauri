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
