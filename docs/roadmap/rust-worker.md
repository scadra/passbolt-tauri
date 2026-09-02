---
title: Rust worker
sidebar_position: 2
---

# Rust worker

Replace the hidden Background webview, which runs the browser extension and OpenPGP.js, with a
sandboxed Rust process built on `passbolt-sdk` and rPGP.

**Status: in progress.** The `feat/rust-worker` branch adds the first crate, `passbolt-core`, and
measures rPGP on the metadata of a large vault.

The app has three webviews since passbolt-desktop: Rendered, the tray popup and Background. The
worker replaces Background only. Rendered and the tray popup stay, as two clients of the same
backend.

## Why

| Today | With the worker |
|---|---|
| The logic and the cryptography run in a hidden webview: `passbolt-browser-extension` 5.11.1 and `openpgp` 6, behind polyfills of the WebExtensions APIs. | The logic runs in Rust on `passbolt-sdk`, with the rPGP engine. No browser extension, no OpenPGP.js, no polyfills. |
| Rust only routes topics and offers native services: keyring, HTTP, clipboard, the tray. It has no OpenPGP library, only the key packet checks of `key_validation.rs`. | One language from the interface's IPC down to the server: the whole backend is Rust and can be tested with `cargo test`. |
| The webview is reloaded at each mode change, so Rust relays the passphrase in two hops (`AuthState`, `deliver_cached_passphrase`), resends the account kit, and both webviews keep `_passbolt_data` in `sessionStorage`. | The worker lives across modes: the relay, the resent account kit and the `sessionStorage` copy on the backend side disappear. |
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

## Keep the isolation

The hidden webview has one quality the migration must not lose: the private key and the parsing
of data from the server stay out of the privileged process, the one that holds the keyring, the
files and the windows. Four ways to keep that in Rust were compared.

| Option | What it isolates | Cost | Verdict |
|---|---|---|---|
| A. A module inside the Tauri process | Nothing at the OS level: only the types | Low | Not enough: hostile parsing and the unlocked key would live next to the keyring. |
| **B. A separate worker process, without network or disk, HTTP through the broker** | A separate memory space and an OS sandbox: the exact equivalent of the hidden webview | Medium, with sandbox code per OS | **Chosen** |
| C. A crypto-only process behind the SDK's `Engine` trait | The private key only; plaintexts and API parsing stay in the main process | Medium | Worse than B for a similar cost. |
| D. The SDK as WASM in wasmtime | Portable memory isolation | High: `passbolt-wasm` targets wasm-bindgen, not WASI, and wasmtime grows the trusted base | Rejected |

Option B works because the SDK's `HttpClient` trait lets every request go through the Tauri
process, as `fetchPolyfill.js` does today. The worker then needs only two pipes, and can lose the
network, the file system and the right to start processes.

## Target architecture

```mermaid
flowchart TB
  subgraph R["Rendered webview: unchanged"]
    UI["React UI, same topics, same IpcMessage"]
  end
  subgraph TP["Tray popup: unchanged"]
    QA["ExtQuickAccess, same topics"]
  end
  subgraph T["Tauri process: the broker, privileged"]
    RTS["RenderedTopicService: whitelist"]
    BTS["BackgroundTopicService: routing"]
    NAT["Native services: keyring, HTTP and cookies, clipboard, downloads, tray"]
    BB["BackgroundBackend trait"]
  end
  subgraph W["passbolt-background-worker: sandboxed, no network, no disk, no fork"]
    REG["EventRegistry"]
    CTRL["Controllers"]
    SVC["Services"]
    SDK["passbolt-sdk with rPGP"]
    HTTP["BrokerHttpClient"]
  end
  UI -- "rendered-ipc-message" --> RTS
  QA -- "tray-ipc-message" --> RTS
  RTS --> BB
  BB -- "anonymous pipes, length and JSON frames" --> REG
  REG --> CTRL --> SVC --> SDK
  SDK --> HTTP
  HTTP -- "passbolt.http.fetch" --> NAT
  BTS --> UI
  BTS --> QA
```

- **Rendered and the tray popup do not change**: same topics, same `IpcMessage` envelope, same
  `localstorage-*` sync, each on its own channel.
- **The router changes little**: `BackgroundTopicService` keeps its cases; only the destination
  moves from `emit_to(webview)` to a write on the pipe. Responses still go back to the webview
  recorded with the request (`WebviewOrigin`).
- **The broker does not depend on the worker's logic**, so it cannot call the cryptography by
  mistake.

### Crates

`src-tauri/` becomes a Cargo workspace. The first member, `passbolt-core`, already exists on
`feat/rust-worker`; the target layout splits it as follows.

| Crate | Role | Notable dependencies |
|---|---|---|
| `background-protocol` | `IpcMessage`, the topic constants moved from `src/topics/`, typed DTOs per topic, framing | `serde` |
| `background-core` | Registry, controllers, services, storage mirror. No OS access. | `passbolt-sdk` with `default-features = false`, `background-protocol` |
| `background-sandbox` | The OS policy of each platform; the only crate allowed to use `unsafe` | `windows`, `libsandbox` FFI |
| `background-worker` (binary) | `main`: applies the sandbox, then reads frames in a loop | The three above |
| `passbolt` (the Tauri app) | The broker | `background-protocol` only |

### Events, controllers, services

The worker keeps the convention of the browser extension, `XxxEvents.listen(worker)` then a
controller, a service and a model, so a topic can be ported one at a time.

```rust
pub trait Controller: Send + Sync + 'static {
    const TOPIC: &'static str;
    type Request: DeserializeOwned;
    type Response: Serialize;
    async fn execute(&self, context: &RequestContext, request: Self::Request)
        -> Result<Self::Response, ControllerError>;
}

pub trait EventGroup {
    fn listen(registry: &mut EventRegistry, dependencies: &Dependencies);
}
```

- `RequestContext` gives what `worker.port` gave: `progress()`, `request_passphrase()`,
  `request_move_strategy()`, `storage()` and `session()`.
- One registry per mode (`import`, `auth`, `workspace`); a topic outside the mode gets an `ERROR`.
- The registry becomes the single source of the whitelist: a test fails if a topic of
  `AllowedTopics` has no controller and is not marked native or worker-to-Rendered.
- `ControllerError` serializes to the error shape the styleguide expects.

## What disappears

At the end of the migration:

- `apps/background-webview/`, its polyfills and its bundles;
- `passbolt-browser-extension` and `openpgp` leave the product; `passbolt-styleguide` stays for
  Rendered;
- the Background window, its capability `capabilities/background-webview.json`, its CSP and its
  embedded `dist`;
- `AuthState`, the passphrase relay, `send_account_kit`, `cookie_service::get_cookie` and the
  `background-ipc-message` listener.

The tray icon, the tray popup and their code in `tray_service.rs`, `tray_handlers.rs` and
`capabilities/tray-popup.json` stay.

## Related

- [Migration phases](migration-phases.md)
- [passbolt-sdk work](passbolt-sdk.md)
- [Security hardening](security-hardening.md)
- [Architecture](../architecture/README.md)
