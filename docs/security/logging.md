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

## What Rust logs

| Area | What is logged | What is kept out |
|---|---|---|
| Topic routing | Topic names, dropped topics, invalid request IDs (`warn!`) | Payloads |
| HTTP proxy | `info!("[HTTP] {} {}", method, url)` for every proxied request. In debug builds: header count, status, body size in bytes, names of harvested cookies. | Cookie values and response bodies (commit `4c422cc`) |
| Cookies | Count of extracted cookies, names of cookies that failed to inject | Values |
| Clipboard | `Clipboard updated (N chars)` | The text |
| Downloads | Target path and size | The content |
| Keyring | `debug!("[Keyring] Account created for {}", username)`, parse errors | The secret |
| Navigation | Allowed and blocked URLs, MFA URL | |
| Protocol handler | In debug builds, the first 80 characters of each `passbolt://` URL and 404 asset paths | |
| Credential cache | `trace!` hit and miss lines | Contents |
| Passphrase relay | Fixed `[MFA_PERF]` lines | The passphrase |

`IpcState` and `CredentialCache` never log message contents, and `diag_log!` in `handlers.rs` prints the topic, timings and thread IDs only.

:::caution
`ipc_listener_service` logs the full raw payload when an event does not parse as an `IpcMessage`: `error!("[IPC] Failed to parse rendered message: {} — payload: {}", ...)`, and the same for Background. This is an `error!`, printed even without `RUST_LOG`. A malformed message that carries a secret would be written to stderr.
:::

## Other JavaScript logs

- `fetchPolyfill.js` in Background logs the method and URL of each proxied request, and the status of the answer.
- `main-workspace.js` logs the length of the text written by its `navigator.clipboard.writeText` override, not the text.
- `externalLinkPolyfill.js` logs the URLs it opens only when `NODE_ENV` is not `production`.
- The isolation hook logs refused commands and event names with `console.error`.

## Checklist for new code

- Log the topic, a length or a count; never `message`, a body, a cookie value, a key or a passphrase.
- Put verbose traces behind `cfg!(debug_assertions)` or at `debug!` or `trace!` level.
- Wrap a secret held by Rust in `Zeroizing` or derive `ZeroizeOnDrop`, and avoid `Debug` output of such types.
- In JavaScript, use `describeMessage` for any payload you log.

## Related

- [Private key and passphrase lifecycle](secrets-lifecycle.md)
- [Known limitations](known-limitations.md)
- [Contributing](../contributing/README.md)
