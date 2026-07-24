---
title: Security
sidebar_position: 1
---

# Security

Understand every security measure of Passbolt Desktop: how the two webviews are isolated, what Rust checks, and where the secrets live.

Passbolt Desktop treats the JavaScript it hosts as untrusted. The visible Rendered webview has no network access and never receives the private key. The hidden Background webview holds the key and runs OpenPGP, but reaches the network only through a Rust proxy that allows the account's server and the pwned passwords API. Rust sits between the two, checks every message against a whitelist, serves all pages from the binary with a strict per-mode CSP, and keeps the account in the OS keyring.

## Pages

| Page | What you learn |
|---|---|
| [Security model and threat model](threat-model.md) | The trust boundaries, what each webview can do, and which control answers which threat. |
| [Webview isolation](webview-isolation.md) | The Tauri isolation hook, the capabilities, unique origins, per-webview listeners and native hardening. |
| [Content Security Policy](content-security-policy.md) | Every CSP directive, per webview and per mode, on each platform. |
| [passbolt:// protocol hardening](protocol-hardening.md) | Path traversal checks, domain and UUID validation, embedded assets and MIME types. |
| [IPC whitelisting and response interception](ipc-whitelisting.md) | The topic whitelist, reserved topics, request ID lifecycle and the RBAC rewrite. |
| [Private key and passphrase lifecycle](secrets-lifecycle.md) | Where the key and the passphrase live, the two-hop passphrase relay, and zeroization. |
| [OS credential storage](credential-storage.md) | The keyring entries, the backend on each OS, and who may write them. |
| [Network access](network-access.md) | The HTTP proxy, origin checks, redirects, TLS and the cookie jar. |
| [Navigation and external links](navigation-and-external-links.md) | Navigation guards, the MFA exception, new windows, downloads and the clipboard. |
| [Key verification](key-verification.md) | Server key verification at sign-in and the checks on a rotated private key. |
| [Logging and secrets hygiene](logging.md) | What is logged, in which builds, and how message contents are kept out. |
