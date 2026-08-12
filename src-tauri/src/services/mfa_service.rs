//! MFA URL validation.
//!
//! Stateless functions that check whether a URL belongs to the MFA verification
//! flow on a given trusted domain. Used by `navigation_service` to decide
//! whether the Rendered WebView is allowed to navigate to an external URL.

pub fn is_mfa_url(url: &str, trusted_domain: &str) -> bool {
    if !super::url_validation::is_trusted_origin(url, trusted_domain) {
        return false;
    }
    let parsed_url = match url::Url::parse(url) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };
    parsed_url.path().starts_with("/mfa/verify/") || has_mfa_completed(url, trusted_domain)
}

/// MFA complete when API redirects to `{domain}/`.
pub fn has_mfa_completed(url: &str, trusted_domain: &str) -> bool {
    if !super::url_validation::is_trusted_origin(url, trusted_domain) {
        return false;
    }
    let parsed_url = match url::Url::parse(url) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };
    // MFA completion is indicated by a redirect to the domain root
    parsed_url.path() == "/" || parsed_url.path().is_empty()
}

/// Build MFA verification URL.
pub fn build_mfa_url(trusted_domain: &str, provider: &str) -> String {
    format!("{}/mfa/verify/{}?redirect=/", trusted_domain, provider)
}