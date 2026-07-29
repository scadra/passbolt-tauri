---
title: Logging and secrets hygiene
sidebar_position: 12
---

# Logging and secrets hygiene

Know what the app writes to its logs, in which builds, and how message contents are kept out of them.

## Where logs go

| Source | Mechanism | Visible when |
|---|---|---|
| Rust `log` macros (`error!`, `warn!`, `info!`, `debug!`, `trace!`) | `env_logger::init()` in `main.rs`, filtered by `RUST_LOG` | Always to stderr, at the level `RUST_LOG` sets. Without `RUST_LOG`, `env_logger` prints errors only. |
| Rust `eprintln!` behind `cfg!(debug_assertions)` and the `diag_log!` macro | Compiled out of release builds | Debug builds |
| Rust `eprintln!("[MFA_PERF] ...")` in `background_handlers.rs` and `auth_service.rs` | Not gated | Every build. They print fixed text only. |
| JavaScript `console.*` | Webview console | DevTools, which only debug builds open (`.devtools(cfg!(debug_assertions))`) |

The npm scripts set the level: `tauri:dev` runs with `RUST_LOG=warn,passbolt=info`, `tauri:dev:debug` with `RUST_LOG=debug`, `tauri:dev:trace` with `RUST_LOG=trace`.

## IPC messages are described, not printed

Both `IPCHandler.js` files (Rendered and Background) log every message they receive. Since commit `3659cfb` ("keep message contents out of the IPC logs"), they print the topic and a description of the payload built by `describeMessage`:

```js title="apps/rendered-webview/src/shared/IPCHandler.js"
function describeMessage(message) {
  if (message === null || typeof message === "undefined") {
    return String(message);
  }
  if (typeof message === "string") {
    return `string(${message.length})`;
  }
  if (Array.isArray(message)) {
    return `array(${message.length})`;
  }
  if (typeof message.body === "string") {
    return `response(status ${message.status}, body ${message.body.length}B)`;
  }
  return `object(${Object.keys(message).length} keys)`;
}
```

Before that commit, the Background console held the passphrase and the private key, and the Rendered console held decrypted secrets. The same commit removed the two `console.log` calls that printed the account kit in `apps/background-webview/src/main-auth.js`.
