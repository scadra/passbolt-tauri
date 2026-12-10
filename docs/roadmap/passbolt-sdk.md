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

## The gaps, in order of need

1. **Session**: `PassboltSdk::login` is the only constructor and there is no lock. Add an
   unauthenticated client (server key check, organization settings), `lock()`, and a passphrase
   given per operation or by a provider.
2. **MFA**: without an `MfaProvider`, the SDK already returns `AuthError::MfaRequired` or
   `MfaUnsupported { providers }`. One error carrying the list of providers would be simpler.
3. **Raw requests**: `get` and `post` are `pub(crate)`. Expose an authenticated request method for
   the endpoints the SDK does not model yet.
4. **Features**: `decrypt_secret_texts_batch` sits behind `native` (reqwest and a full tokio).
   Decouple batch decryption from reqwest so the worker builds without a network stack.
5. **Blocking crypto**: rPGP runs synchronously inside the future. Move RSA and S2K work to a
   thread pool.
6. **Zeroization**: decrypted secrets come out as plain `String`. Offer `Zeroizing` or
   `SecretString` variants.
7. **Missing endpoints**: account kit import and check, key info and passphrase check, RBAC and
   roles, account settings, user passphrase policies, MFA settings, action logs, secret history,
   missing metadata private keys, key passphrase rotation, account recovery, avatar, resend
   invitation, export policies.
8. **KDBX**: move `crates/passbolt-cli/src/keepass/` into the SDK or a shared crate.

## Workarounds until then

- Lock by dropping the client, unlock by signing in again, as `passbolt-mcp` does. Before login,
  use the free functions `auth::fetch_server_key` and `crypto::parse_private_key`.
- The worker owns its `BrokerHttpClient`, so it can call missing endpoints itself with the same
  cookies and `csrfToken`.
- Enable `native` in the worker: reqwest is compiled but never used, and the sandbox forbids the
  network anyway.
- Cryptography missing from the SDK (account kit signature, key passphrase change, account
  recovery): depend on the `pgp` crate directly in the worker's core crate.

## Integration constraints

- **Rust 1.88**, required by `pgp` 0.21: `rust-version` moves from 1.80.0 to 1.88 (done on
  `feat/rust-worker`).
- **rPGP only**: `default-features = false`, since the default `openpgpjs` feature embeds QuickJS.
- **Optimized crypto in debug**: copy the `opt-level = 3` overrides of the SDK's workspace.
- **Pinned source**: a `git` dependency with a pinned `rev` for CI, or the crates.io release.

## Related

- [Rust worker](rust-worker.md)
- [Migration phases](migration-phases.md)
