use std::collections::HashMap;

use passbolt::services::http_fetch_service::{
    build_http_client, classify_origin, forwardable_headers, harvest_cookies, is_same_origin,
    session_cookie_header, RequestOrigin,
};
use passbolt::state::cookie_state::CookieState;

const TRUSTED: &str = "https://passbolt.example.com";

#[test]
fn test_classify_trusted_domain() {
    assert_eq!(
        classify_origin("https://passbolt.example.com/users/me.json", Some(TRUSTED)),
        Some(RequestOrigin::Trusted)
    );
}

#[test]
fn test_classify_pwnedpasswords() {
    assert_eq!(
        classify_origin("https://api.pwnedpasswords.com/range/5BAA6", Some(TRUSTED)),
        Some(RequestOrigin::PwnedPasswords)
    );
}

#[test]
fn test_classify_pwnedpasswords_without_account() {
    assert_eq!(
        classify_origin("https://api.pwnedpasswords.com/range/5BAA6", None),
        Some(RequestOrigin::PwnedPasswords)
    );
}

#[test]
fn test_classify_unknown_host_is_refused() {
    assert_eq!(classify_origin("https://attacker.example/steal", Some(TRUSTED)), None);
}

#[test]
fn test_classify_lookalike_host_is_refused() {
    assert_eq!(
        classify_origin("https://passbolt.example.com.attacker.example/", Some(TRUSTED)),
        None
    );
}

#[test]
fn test_session_cookies_go_to_the_trusted_domain() {
    let cookies = CookieState::default();
    cookies.set_cookie("passbolt_session", "abc");
    assert_eq!(
        session_cookie_header(RequestOrigin::Trusted, &cookies),
        Some("passbolt_session=abc".to_string())
    );
}

#[test]
fn test_session_cookies_never_go_to_pwnedpasswords() {
    let cookies = CookieState::default();
    cookies.set_cookie("passbolt_session", "abc");
    cookies.set_cookie("csrfToken", "def");
    assert_eq!(session_cookie_header(RequestOrigin::PwnedPasswords, &cookies), None);
}

fn headers(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn test_all_headers_are_forwarded_to_the_trusted_domain() {
    let request_headers = headers(&[("X-CSRF-Token", "token"), ("Accept", "application/json")]);
    assert_eq!(forwardable_headers(RequestOrigin::Trusted, &request_headers).len(), 2);
}

#[test]
fn test_credential_headers_are_not_forwarded_to_pwnedpasswords() {
    let request_headers = headers(&[
        ("X-CSRF-Token", "token"),
        ("Cookie", "passbolt_session=abc"),
        ("Authorization", "Bearer abc"),
        ("Proxy-Authorization", "Basic abc"),
        ("Accept", "text/plain"),
    ]);
    let forwarded = forwardable_headers(RequestOrigin::PwnedPasswords, &request_headers);
    assert_eq!(forwarded.len(), 1);
    assert_eq!(forwarded[0].0, "Accept");
}

#[test]
fn test_cookies_of_the_trusted_domain_are_stored() {
    let cookies = CookieState::default();
    let set_cookie = ["passbolt_session=abc; path=/; HttpOnly", "csrfToken=def; path=/"];
    harvest_cookies(RequestOrigin::Trusted, set_cookie.into_iter(), &cookies);
    assert_eq!(cookies.get_cookie("passbolt_session"), Some("abc".to_string()));
    assert_eq!(cookies.get_cookie("csrfToken"), Some("def".to_string()));
}

#[test]
fn test_cookies_of_pwnedpasswords_are_ignored() {
    let cookies = CookieState::default();
    cookies.set_cookie("passbolt_session", "abc");
    let set_cookie = ["passbolt_session=forged; path=/", "tracker=1"];
    harvest_cookies(RequestOrigin::PwnedPasswords, set_cookie.into_iter(), &cookies);
    assert_eq!(cookies.get_cookie("passbolt_session"), Some("abc".to_string()));
    assert_eq!(cookies.get_cookie("tracker"), None);
}

fn url(value: &str) -> url::Url {
    url::Url::parse(value).unwrap()
}

#[test]
fn test_same_origin_ignores_the_path() {
    assert!(is_same_origin(
        &url("https://passbolt.example.com/auth/login"),
        &url("https://passbolt.example.com/users/me.json")
    ));
}

#[test]
fn test_same_origin_treats_the_default_port_as_explicit() {
    assert!(is_same_origin(
        &url("https://passbolt.example.com/"),
        &url("https://passbolt.example.com:443/")
    ));
}

#[test]
fn test_another_host_is_another_origin() {
    assert!(!is_same_origin(
        &url("https://passbolt.example.com/"),
        &url("https://attacker.example/")
    ));
}

#[test]
fn test_another_scheme_is_another_origin() {
    assert!(!is_same_origin(
        &url("https://passbolt.example.com/"),
        &url("http://passbolt.example.com/")
    ));
}

#[test]
fn test_another_port_is_another_origin() {
    assert!(!is_same_origin(
        &url("https://passbolt.example.com/"),
        &url("https://passbolt.example.com:8443/")
    ));
}

/// Serve one canned HTTP response per connection, and return the address.
fn serve(responses: Vec<String>) -> std::net::SocketAddr {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for response in responses {
            let Ok((mut stream, _peer)) = listener.accept() else {
                return;
            };
            let mut buffer = [0_u8; 2048];
            let _ = stream.read(&mut buffer);
            let _ = stream.write_all(response.as_bytes());
        }
    });
    address
}

fn redirect_to(location: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
}

fn ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[test]
fn test_a_redirection_to_another_origin_is_not_followed() {
    let other = serve(vec![ok("other origin")]);
    let first = serve(vec![redirect_to(&format!("http://{other}/landing"))]);

    let response = tauri::async_runtime::block_on(
        build_http_client().get(format!("http://{first}/start")).send(),
    )
    .unwrap();

    assert_eq!(response.status().as_u16(), 302);
}

#[test]
fn test_a_redirection_on_the_same_origin_is_followed() {
    let server = serve(vec![redirect_to("/landing"), ok("same origin")]);

    let response = tauri::async_runtime::block_on(async {
        let response = build_http_client()
            .get(format!("http://{server}/start"))
            .send()
            .await
            .unwrap();
        (response.status().as_u16(), response.text().await.unwrap())
    });

    assert_eq!(response, (200, "same origin".to_string()));
}

#[test]
fn test_classify_without_trusted_domain_is_refused() {
    assert_eq!(classify_origin("https://passbolt.example.com/", None), None);
}
