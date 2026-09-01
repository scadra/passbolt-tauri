---
title: Security
sidebar_position: 1
---

# Security

Understand every security measure of Passbolt Desktop: how the three webviews are isolated, what Rust checks, and where the secrets live.

Passbolt Desktop treats the JavaScript it hosts as untrusted. The visible webviews, the main Rendered window and the tray quick access popup, have no network access and never receive the private key. The hidden Background webview holds the key and runs OpenPGP, but reaches the network only through a Rust proxy that allows the account's server and the pwned passwords API. Rust sits between them, checks every message against a whitelist, serves all pages from the binary with a strict per-mode CSP, and keeps the account in the OS keyring.

## Pages

| Page | What you learn |
|---|---|
| [Security model and threat model](threat-model.md) | The trust boundaries, what each webview can do, and which control answers which threat. |
| [Webview isolation](webview-isolation.md) | The Tauri isolation hook, the capabilities, unique origins, the three IPC channels and native hardening on each OS. |
| [Content Security Policy](content-security-policy.md) | Every CSP directive, per webview and per mode, on each platform. |
| [passbolt:// protocol hardening](protocol-hardening.md) | Path traversal checks, domain and UUID validation, embedded assets and MIME types. |
| [IPC whitelisting and response interception](ipc-whitelisting.md) | The topic whitelist, reserved topics, request IDs tagged with their origin, and the RBAC rewrite. |
| [Private key and passphrase lifecycle](secrets-lifecycle.md) | Where the key and the passphrase live, the two-hop passphrase relay, and zeroization. |
| [OS credential storage](credential-storage.md) | The keyring entries, the backend on each OS, and who may write them. |
| [Network access](network-access.md) | The HTTP proxy, origin checks, redirects, TLS and the cookie jar. |
| [Navigation and external links](navigation-and-external-links.md) | Navigation guards, the MFA exception, new windows, downloads and the clipboard. |
| [Key verification](key-verification.md) | Server key verification at sign-in and the checks on a rotated private key. |
| [Logging and secrets hygiene](logging.md) | What is logged, in which builds, and how message contents are kept out. |
| [Known limitations and hardening ideas](known-limitations.md) | Gaps visible in the code, with ideas to close them. |

## Key facts

- Three webviews, three random UUID origins per run under `.passbolt.localhost`: Rendered, Background and the tray popup.
- No CSP lists the Passbolt server in `connect-src`; Background reaches HTTPS only through `passbolt.http.fetch`.
- Rust allows HTTP requests to the trusted domain and `https://api.pwnedpasswords.com` only, compares scheme, host and port, sends the session to the Passbolt server only, and follows same-origin redirects only.
- Rendered and the tray popup cannot send 22 reserved topics, and a Background response is delivered only to a request still pending, on the channel of the webview that made it.
- The private key is stored encrypted in the OS keyring; Rust never decrypts it, and checks a rotated key before storing it. The passphrase is never stored and is held by Rust in a `Zeroizing` value between sign-in and the workspace.
- WebView2 is hardened on Windows (context menus, accelerator keys, autofill, password autosave, DevTools off); WKWebView on macOS; nothing yet on Linux.

## Next steps

- Start with the [Security model and threat model](threat-model.md).
- Read the [Architecture](../architecture/README.md) and [IPC](../ipc/README.md) sections for the full message flow.
- Back to the [Introduction](../README.md).
