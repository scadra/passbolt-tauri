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
