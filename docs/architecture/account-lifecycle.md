---
title: Account lifecycle
sidebar_position: 10
---

# Account lifecycle

This page follows an account from its first import to sign-in, MFA, the workspace, logout and session expiry, naming every message and Rust function on the way.

## The big picture

```mermaid
flowchart LR
  A["First launch, no account"] -->|import account kit| B["Account saved in keyring"]
  B --> C["Auth: sign in"]
  C -->|wrong passphrase on a new import| A
  C -->|MFA required| D["Server MFA page in Rendered"]
  C -->|signed in| E["Workspace"]
  D -->|verified| E
  E -->|logout| C
  E -->|session expired| C
  F["Next launch, account found"] --> C
```
