---
title: Rust worker
sidebar_position: 2
---

# Rust worker

Replace the hidden Background webview, which runs the browser extension and OpenPGP.js, with a
sandboxed Rust process built on `passbolt-sdk` and rPGP.

**Status: in progress.** The `feat/rust-worker` branch adds the first crate, `passbolt-core`, and
measures rPGP on the metadata of a large vault.

## Why

| Today | With the worker |
|---|---|
| The logic and the cryptography run in a hidden webview: `passbolt-browser-extension` 5.11.1 and `openpgp` 6, behind polyfills of the WebExtensions APIs. | The logic runs in Rust on `passbolt-sdk`, with the rPGP engine. No browser extension, no OpenPGP.js, no polyfills. |
| Rust only routes topics and offers native services: keyring, HTTP, clipboard. It has no OpenPGP library. | One language from the interface's IPC down to the server: the whole backend is Rust and can be tested with `cargo test`. |
| The webview is reloaded at each mode change, so Rust relays the passphrase in two hops (`AuthState`, `deliver_cached_passphrase`) and resends the account kit. | The worker lives across modes: the relay and the resent account kit disappear. |
| On a development server with 4,355 resources, the webview stopped after about 1,500 while OpenPGP.js decrypted their v5 metadata. | rPGP decrypts the same metadata in 0.10 s to 1.34 s on 10 threads (see below). |

### What rPGP measured

The spike on `feat/rust-worker` (`tests/metadata_decryption.rs`, release mode, 10 cores, 4,355
resources):

| Decryption | RSA-2048 | Curve25519 |
|---|---|---|
| With the private key, 1 thread | 7.48 s | 0.85 s |
| With the private key, 10 threads | 1.34 s | 0.10 s |
| With session keys, 1 thread | 0.22 s | 0.23 s |
| With session keys, 10 threads | 0.07 s | 0.04 s |

```bash
cargo test -p passbolt-core --release --test metadata_decryption -- --ignored --nocapture
```
