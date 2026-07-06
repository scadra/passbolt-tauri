---
title: The passbolt:// protocol
sidebar_position: 6
---

# The passbolt:// protocol

This page explains how both webviews get their HTML, scripts, styles, fonts and images from the binary through the custom `passbolt://` protocol.

## Why a custom protocol

- **Nothing on disk.** The bundles are embedded in the executable with `rust-embed`, so they cannot be swapped after installation.
- **One origin per webview.** Each webview gets its own host, so the browser engine treats them as two unrelated sites.
- **A CSP per page.** The index page is generated on each request with a Content Security Policy that depends on the webview and the mode.

## Origins

Each webview has a UUID v4, generated once per run in `NavigationState::default()`. Its origin is built from `config::PROTOCOL_SCHEME` (`passbolt`) and `config::DOMAIN_SUFFIX` (`.passbolt.localhost`):

| Platform | Origin seen by the webview | Built by |
|---|---|---|
| macOS, Linux | `passbolt://UUID.passbolt.localhost/` | `config::browser_origin()` |
| Windows | `https://passbolt.UUID.passbolt.localhost/` | `config::browser_origin()` |

On Windows, WebView2 maps custom schemes to `https://SCHEME.HOST/` when `use_https_scheme(true)` is set, which `webview_service` does on Windows only. Webviews are then created with `WebviewUrl::External` and navigated with URLs rewritten by `config::to_navigation_url()`, which replaces `passbolt://` with `https://passbolt.`. The protocol handler still receives `passbolt://` URLs: Tauri maps them back.

:::note
The suffix is `.passbolt.localhost`, not `.passbolt.local`. Chromium treats only `*.localhost` as a secure context, and the Tauri isolation bridge needs `crypto.subtle`, which only exists in secure contexts. WKWebView treats custom schemes as secure whatever the host.
:::

Page URLs follow one pattern, built by `webview_service::build_webview_url()`:

```text
passbolt://UUID.passbolt.localhost/apps/WEBVIEW/index-MODE.html
```

where `WEBVIEW` is `rendered-webview` or `background-webview` and `MODE` is `import`, `auth` or `workspace`.

## Registration

`main.rs` registers the handler with `register_asynchronous_uri_scheme_protocol(config::PROTOCOL_SCHEME, ...)`. The closure gets the `AppState` from the app handle, calls `ProtocolService::handle_request(&url, &state)` and passes the response to the responder. `ProtocolService` holds only `isolation_schema`; it reads the UUIDs and the trusted domain from the state on every request, so a domain set during the import is used by the next page.
