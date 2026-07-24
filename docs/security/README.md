---
title: Security
sidebar_position: 1
---

# Security

Understand every security measure of Passbolt Desktop: how the two webviews are isolated, what Rust checks, and where the secrets live.

Passbolt Desktop treats the JavaScript it hosts as untrusted. The visible Rendered webview has no network access and never receives the private key. The hidden Background webview holds the key and runs OpenPGP, but reaches the network only through a Rust proxy that allows the account's server and the pwned passwords API. Rust sits between the two, checks every message against a whitelist, serves all pages from the binary with a strict per-mode CSP, and keeps the account in the OS keyring.
