//! URL origin validation — prevents SSRF via prefix-matching bypass.
//!
//! Provides `is_trusted_origin()` to compare two URLs by their parsed host and scheme,
//! rather than naive `starts_with()` string matching which allows
//! `https://trusted.com.attacker.com` to pass as trusted.

/// Validate origin against trusted domain (prevents SSRF via subdomain bypass).
pub fn is_trusted_origin(candidate_url: &str, trusted_domain: &str) -> bool {
    let parsed_candidate = match url::Url::parse(candidate_url) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };
    let parsed_trusted = match url::Url::parse(trusted_domain) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };

    let candidate_host = parsed_candidate.host_str().unwrap_or("");
    let trusted_host = parsed_trusted.host_str().unwrap_or("");
    let candidate_scheme = parsed_candidate.scheme();
    let trusted_scheme = parsed_trusted.scheme();
    let candidate_port = parsed_candidate.port_or_known_default();
    let trusted_port = parsed_trusted.port_or_known_default();

    candidate_scheme == trusted_scheme
        && candidate_host == trusted_host
        && candidate_port == trusted_port
}
