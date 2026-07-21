---
title: HTTP fetch and cookies
sidebar_position: 6
---

# HTTP fetch and cookies

This page documents how Rust performs every HTTP request of the Background webview (`http_fetch_service`) and keeps the session cookies (`CookieState`, `cookie_service`).

Neither webview talks to the network. The Background CSP has no HTTPS origin in `connect-src`; its fetch polyfill sends each request over IPC on `passbolt.http.fetch`, and Rust makes it with `reqwest`.
