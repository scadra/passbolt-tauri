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

## New windows and external links

Neither webview may open a window. Both builders return `NewWindowResponse::Deny` from `on_new_window`.

For the Rendered webview, `handle_new_window_requested` first checks the URL against two lists and, if it matches, opens it in the system browser with the opener plugin:

| List | Entries | Match |
|---|---|---|
| `ALLOWED_EXTERNAL_PREFIXES` | `https://help.passbolt.com/`, `https://www.passbolt.com/` | Prefix |
| `ALLOWED_EXTERNAL_EXACT` | `https://en.wikipedia.org/wiki/Phishing` | Exact |

Any other URL is logged as `Blocked new window request` and dropped. The Background builder does not call the opener at all.

### The JavaScript side

The Rendered webview's `externalLinkPolyfill.js`, imported in every Rendered entry point, catches external links before the native handler:

- it replaces `window.open` for `http:` and `https:` URLs on another host, and returns a stub window object;
- it intercepts clicks on `<a>` elements in the capture phase;
- in both cases it calls `openUrl` from `@tauri-apps/plugin-opener`, which the isolation hook lets through as `plugin:opener|open_url`.

That command is governed by the `rendered-webview` capability: `opener:allow-open-url` scoped to the same three URLs as above. The capability also lists `opener:default`, which in `tauri-plugin-opener` 2.5.3 includes `allow-default-urls` (`http://*`, `https://*`, `mailto:*`, `tel:*`) and `allow-reveal-item-in-dir`. Tauri merges the scopes of the permissions granted to a window, so the narrow scope is not the only one that applies.
