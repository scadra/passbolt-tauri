---
title: Private key and passphrase lifecycle
sidebar_position: 7
---

# Private key and passphrase lifecycle

Follow the private key and the passphrase from the keyring to the Background webview and back: where each copy lives, for how long, and when it is wiped.

## What is secret

| Secret | Form | Stored at rest |
|---|---|---|
| Private key | Armored OpenPGP block, encrypted with the passphrase | OS keyring entry `account-secret`, field `user_private_armored_key` |
| Passphrase | Plain text typed by the user | Never |
| Session cookies, CSRF token | `name=value` pairs | Never: `CookieState` lives in memory only |
| Decrypted secrets | Plain text | Never by Rust; Background decrypts them on demand |

The private key never leaves the keyring unencrypted: Rust holds no OpenPGP library and never decrypts it. Only Background can unlock it, with the passphrase.
