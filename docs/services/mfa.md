---
title: MFA
sidebar_position: 3
---

# MFA

This page documents `mfa_service` and how the multi-factor verification flow runs across `auth_service`, `cookie_service` and `navigation_service`.

The desktop app does not render MFA forms itself: it navigates the Rendered webview to the Passbolt server's own `/mfa/verify/...` page, then detects the redirect that ends the verification.

## mfa_service

`src-tauri/src/services/mfa_service.rs` holds three stateless functions. It reads no state; callers pass the trusted domain.

### is_mfa_url

Check whether a URL belongs to the MFA flow on the trusted domain.

```rust
pub fn is_mfa_url(url: &str, trusted_domain: &str) -> bool
```

| Parameter | Description |
|---|---|
| `url` | The URL Rendered is about to navigate to. |
| `trusted_domain` | The account domain, for example `https://passbolt.example.com`. |

Returns true when `url_validation::is_trusted_origin(url, trusted_domain)` holds (same scheme, host and port) and the path starts with `/mfa/verify/`, or when `has_mfa_completed` holds.

### has_mfa_completed

Check whether a URL is the terminal redirect of a successful verification.

```rust
pub fn has_mfa_completed(url: &str, trusted_domain: &str) -> bool
```

Returns true when the URL is on the trusted origin and its path is `/` or empty. Query strings are ignored.

### build_mfa_url

```rust
pub fn build_mfa_url(trusted_domain: &str, provider: &str) -> String
```

Returns `{trusted_domain}/mfa/verify/{provider}?redirect=/`, for example `https://passbolt.example.com/mfa/verify/totp?redirect=/`.

## The MFA flow

```mermaid
sequenceDiagram
    participant BG as Background
    participant R as Rust
    participant RV as Rendered
    participant S as Passbolt server
    BG->>R: passbolt.auth.redirect-to-mfa with passphrase and provider
    R->>R: mark_signed_in, hide the tray popup, auth.set_passphrase
    R->>RV: inject_cookies_into_webview
    R->>R: navigation.set_mfa_active true
    R->>RV: navigate to /mfa/verify/PROVIDER?redirect=/
    RV->>S: user completes the second factor
    S-->>RV: 302 to the domain root
    RV->>R: on_navigation with the root URL
    R->>R: has_mfa_completed is true, block the redirect
    R->>R: auth_service::handle_mfa_completed
    R->>R: set_mfa_active false, redirect_to_workspace
    R->>RV: extract_cookies_from_webview, async
    BG->>R: passbolt.background.is-ready in workspace mode
    R->>BG: passbolt.background.store-passphrase
    R->>RV: navigate to index-workspace.html
```

### 1. Start: require_mfa

`auth_service::require_mfa` receives an `MfaRequest` (`passphrase`, `provider` defaulting to `totp`). It marks the account as signed in, because the server already accepted the key and the passphrase, then:

- hides the tray popup, which cannot host the MFA page if the sign-in started there;
- caches the passphrase in `AuthState` for the later workspace transition;
- copies every cookie of `CookieState` into the Rendered webview for the trusted domain (`secure`, `http_only`, `SameSite::Lax`, path `/`), so the server recognises the session. It then reads the cookies back with `cookies_for_url` and logs their names at info level (`DIAG` lines), to show whether the injection finished before the navigation;
- sets `NavigationState::mfa_active` to true, which opens the navigation guard to MFA URLs;
- navigates Rendered to `build_mfa_url(domain, provider)`.

### 2. During: the navigation guard

`navigation_service::rendered_navigation_starting` lets Rendered leave its own `passbolt://` origin only when `mfa_active` is true and `is_mfa_url` holds. Any other external URL is refused.

### 3. End: detect the terminal redirect

Two places detect `has_mfa_completed`, both only while `mfa_active` is true:

| Where | When | What it does |
|---|---|---|
| `rendered_navigation_starting` | The 302 to the root is about to load | Calls `auth_service::handle_mfa_completed` and returns false, so the user stays on the MFA page until the workspace is ready. |
| `check_mfa_completion`, from `on_page_load` `Finished` of the Rendered webview | A root page finished loading | Calls `navigation_service::handle_mfa_completed_from_page_load`, which calls `auth_service::handle_mfa_completed`. |

`auth_service::handle_mfa_completed` sets `mfa_active` to false, calls `auth_service::redirect_to_workspace`, and, in an async task, calls `cookie_service::extract_cookies_from_webview` to copy the MFA cookies back into `CookieState`. The task runs off the main thread because `cookies_for_url` deadlocks on the Windows main thread.

### 4. Reset

`NavigationState::reset_ready_flags`, called by every `reset_for_navigation`, also sets `mfa_active` to false: any mode transition closes the MFA allowlist.

:::note
The supported providers are whatever the server accepts in `/mfa/verify/PROVIDER`: the tests cover `totp`, `yubikey` and `duo`. Duo configuration itself is denied on desktop by `rbac_service` (`Duo.configuration`).
:::

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/services/mfa_service.rs` | `is_mfa_url_matches_totp`, `_yubikey`, `_duo`, `is_mfa_url_matches_terminal_redirect`, `is_mfa_url_rejects_other_domains`, `is_mfa_url_rejects_non_mfa_paths`, `has_mfa_completed_detects_root_with_trailing_slash`, `..._without_trailing_slash`, `has_mfa_completed_rejects_mfa_page`, `build_mfa_url_formats_correctly`. |
| `src-tauri/tests/services/navigation_service.rs` | `mfa_active_allows_mfa_verification_url`, `mfa_active_blocks_non_mfa_url_on_trusted_domain`, `mfa_active_blocks_mfa_url_on_wrong_domain`, `mfa_active_detects_completion`, `mfa_active_resets_on_mode_transition`, `mfa_inactive_by_default`. |

## Related

- [Authentication and account](auth-and-account.md): `require_mfa` and the passphrase relay.
- [HTTP fetch and cookies](http-fetch-and-cookies.md): the cookie jar copied in and out of the webview.
- [Navigation and webviews](navigation-and-webviews.md): the guard that allows MFA URLs.
- [System tray](tray.md): signing in from the tray popup, then finishing MFA in the main window.
- [Validation helpers](validation.md): `is_trusted_origin`.
