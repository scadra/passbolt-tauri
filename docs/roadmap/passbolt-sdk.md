---
title: passbolt-sdk work
sidebar_position: 4
---

# passbolt-sdk work

See what `passbolt-sdk` must gain for the Rust worker, and what stays in the desktop app.

**Status: planned.** None of it blocks the start: `passbolt-core` builds on the published SDK
(`switch-case-passbolt-sdk` 0.1.11, `default-features = false` for rPGP only), and each gap has a
workaround in the app.

## What the SDK already covers

Login (GPGAuth), v4 and v5 resources, secrets, sharing, folders, groups with re-encryption, tags,
comments, metadata, CSV import and export. It also exposes two extension points the worker relies
on:

| Trait | Use in the worker |
|---|---|
| `HttpClient` | `BrokerHttpClient` sends every request through the Tauri process, with its cookie jar and the `csrfToken`. |
| `Engine` | The OpenPGP engine: rPGP, picked explicitly by `passbolt_core::openpgp()`. |

## Where the line goes

The rule: what carries cryptography or an invariant of the Passbolt protocol, or what a second
client (CLI, MCP server, bindings) needs, goes into the SDK. The rest stays in the app, which calls
the API through the SDK's public request method.

| Into passbolt-sdk | Stays in the desktop app |
|---|---|
| A public authenticated request method (session and CSRF): it lets the app write its own endpoints. | Account kit: import, check (with the SDK's signature primitive), keyring storage. |
| `lock()` and unlock without a new login; an unauthenticated client. | Passphrase: input, how long it is remembered, the lock policy. |
| Crypto primitives: verify a signed message, change the passphrase of a private key, read a key's info (fingerprint, algorithm, expiry, identities). | MFA: all the interaction (Yubikey, Duo, TOTP) in the server's page shown by Rendered; MFA settings. |
| Shared-crypto flows: share missing metadata private keys, trust a metadata key, secret history, account recovery (last). | Server trust: storing the pinned key and the dialog when it changes. |
| Reading RBAC and roles. | Session: keep-alive, expiry, mode transitions. |
| MFA: detect and report the required providers, without Yubikey or Duo interaction. | The registry, controllers, styleguide DTOs, storage mirror, progress, dialogs. |
| Crypto off the executor thread, zeroized outputs, batch decryption without the `native` feature. | Theme, locale, security token, grid settings, the desktop RBAC overrides. |
| KDBX, moved out of the CLI into a shared crate. | Clipboard, downloads, export to a file, avatar; REST endpoints without crypto that only the UI needs. |
