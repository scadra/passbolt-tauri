---
title: Validation helpers
sidebar_position: 5
---

# Validation helpers

This page documents the two pure validation modules: `url_validation` (origin comparison) and `key_validation` (a minimal OpenPGP packet reader).

Both live in `src-tauri/src/services/`, read no state, and carry their unit tests inline.

## url_validation

### is_trusted_origin

Check that a URL is on the same origin as a trusted domain.

```rust
pub fn is_trusted_origin(candidate_url: &str, trusted_domain: &str) -> bool
```

| Parameter | Description |
|---|---|
| `candidate_url` | The URL to check, for example `https://passbolt.example.com/users/me.json`. |
| `trusted_domain` | The reference origin, for example `https://passbolt.example.com` (a trailing slash is fine). |

Both strings are parsed with the `url` crate. The function returns true only when the scheme, the host and `port_or_known_default()` are equal. It returns false when either string fails to parse.

It replaces a `starts_with` comparison, which `https://passbolt.example.com.attacker.example` would pass.

| Candidate | Trusted | Result |
|---|---|---|
| `https://passbolt.example.com/api/users.json` | `https://passbolt.example.com` | true |
| `https://passbolt.example.com:443/` | `https://passbolt.example.com` | true |
| `https://passbolt.example.com.attacker.com/api/` | `https://passbolt.example.com` | false |
| `http://passbolt.example.com/api/` | `https://passbolt.example.com` | false |
| `https://passbolt.example.com:8443/api/` | `https://passbolt.example.com` | false |
| `not-a-valid-url` | `https://passbolt.example.com` | false |

Callers: `http_fetch_service::classify_origin` (Passbolt server and `https://api.pwnedpasswords.com`), `mfa_service::is_mfa_url` and `mfa_service::has_mfa_completed`.

Inline tests (11): `test_matching_origin`, `test_matching_origin_with_trailing_slash`, `test_subdomain_attack_blocked`, `test_scheme_mismatch_blocked`, `test_different_host_blocked`, `test_malformed_candidate_returns_false`, `test_malformed_trusted_returns_false`, `test_empty_strings_return_false`, `test_pwnedpasswords_origin`, `test_pwnedpasswords_subdomain_attack_blocked`, `test_port_mismatch_blocked`.
