---
title: Security hardening
sidebar_position: 5
---

# Security hardening

Track the security work: what the D0 hardening already fixed, what comes next, and what the Rust
worker adds.

Most items below can ship before the worker. Some disappear with it, and are marked so: fix them
only if the worker is far away.

## Done: the D0 hardening

Merged on `master` with `security/d0-hardening`, then the IPC log fix.

| Area | Fix | Commits |
|---|---|---|
| HTTP proxy | Credential headers are dropped on third-party requests (`api.pwnedpasswords.com`). | `0e1fa7d` |
| HTTP proxy | Cookies set by a third party are ignored. | `f9acff8` |
| HTTP proxy | Only same-origin redirects are followed. | `5e7f6ac` |
| Logs | Cookie values and response bodies stay out of debug logs. | `4c422cc` |
| Logs | IPC message contents stay out of the logs. | `3659cfb` |
| Account | An import is rolled back only while one is pending, and ends once the account signs in. | `98bdd23`, `db3fc04`, `d45f44f` |
| IPC | Rendered may not send the reserved topics. | `ce6bc73`, `e869ea5` |
| IPC | Request IDs expire after thirty minutes; a response nobody waits for is dropped; a response is claimed with its original topic. | `027a66a`, `b4e3206`, `6b8c639` |
| IPC | Answers of Rendered to Background's prompts are tracked and delivered. | `37d68d7`, `d735038` |
| Secrets | The cached passphrase is handed out zeroized. | `8229a5a` |
| Keys | A rotated private key must be the account's key, and the cached key is replaced. | `a61298f`, `67a2617`, `0e326fa`, `9e89010`, `f9e606d` |
