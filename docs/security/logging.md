---
title: Logging and secrets hygiene
sidebar_position: 12
---

# Logging and secrets hygiene

Know what the app writes to its logs, in which builds, and how message contents are kept out of them.

## Where logs go

| Source | Mechanism | Visible when |
|---|---|---|
| Rust `log` macros (`error!`, `warn!`, `info!`, `debug!`, `trace!`) | `env_logger::init()` in `main.rs`, filtered by `RUST_LOG` | Every build, to stderr, at the level `RUST_LOG` sets. Without `RUST_LOG`, `env_logger` prints errors only. `debug_service::init_logger`, which would skip the logger in release builds, is never called. |
| Rust `eprintln!` behind `cfg!(debug_assertions)`, `debug_service::trace_debug`, `trace_page_lock` and the `diag_log!` macro | Compiled out of release builds | Debug builds |
| Rust `eprintln!("[MFA_PERF] ...")` in `background_handlers.rs` and `auth_service.rs` | Not gated | Every build. They print fixed text only. |
| JavaScript `Logger` (`apps/*/src/shared/Logger.js`) | `console.*` unless `process.env.NODE_ENV` is `production` | See below |
| JavaScript `console.*` | Webview console | DevTools, which only debug builds open (`.devtools(cfg!(debug_assertions))`; on Windows, `SetAreDevToolsEnabled(false)` in every build) |

The npm scripts set the level: `tauri:dev` runs with `RUST_LOG=warn,passbolt=info`, `tauri:dev:debug` with `RUST_LOG=debug`, `tauri:dev:trace` with `RUST_LOG=trace`.

### The JavaScript Logger

`Logger.js` exists in both apps with `debug`, `info`, `warn` and `error`, each prefixed `[Background]` or `[Rendered]`, and silent when `NODE_ENV` is `production`. The project rule `.claude/rules/use-logger-not-console.md` asks new code to use it.

:::caution
Both `webpack.config.js` files set `mode: 'development'`, so webpack defines `NODE_ENV` as `development` in every bundle, the shipped ones included: the `Logger` is never silent, and neither are the `process.env.NODE_ENV !== 'production'` checks of `externalLinkPolyfill.js`. Only the Background `IPCHandler.js` uses `Logger` today; the other files still call `console.*` directly.
:::

## IPC messages are described, not printed

Both `IPCHandler.js` files log every message they receive, and the Rendered one every message it emits. They print the topic, the `requestId`, the status and a description of the payload built by `describeMessage`, never the payload (commit `3659cfb`, "keep message contents out of the IPC logs"):

```js title="apps/background-webview/src/shared/IPCHandler.js"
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

The tray popup uses the Rendered `IPCHandler` on the `tray-ipc-*` channels, with the same logging.

## What Rust logs

| Area | What is logged | What is kept out |
|---|---|---|
| Topic routing | Topic names, origin (`Rendered` or `Tray`), `requestId`, dropped topics, invalid request IDs | Payloads |
| Tray channel | `[IPC tray] >>> raw payload (N bytes)`, then topic, `requestId` and status | The payload: the popup sends passphrases and decrypted secrets |
| Forwarding | `forward_to_tray`: topic, status, `requestId`; `diag_log!` in debug builds: topic, timings, thread IDs | Payloads |
| HTTP proxy | `info!("[HTTP] {} {}", method, url)` for every proxied request. In debug builds: header count, status, body size in bytes, names of harvested cookies. | Cookie values and response bodies (commit `4c422cc`) |
| Cookies | Names and count of the cookies injected before MFA, and of those the webview reports back (`DIAG` lines, info level); count of extracted cookies | Values |
| Clipboard | `Clipboard updated (N chars)` | The text |
| Downloads | Target path and size | The content |
| Keyring | `debug!("[Keyring] Account created for {}", username)`, parse errors | The secret |
| Key rotation | `Refusing the rotated private key: REASON` | The key |
| Navigation | Allowed and blocked URLs, MFA URL, new window requests | |
| Protocol handler | In debug builds, the first 80 characters of each `passbolt://` URL and 404 asset paths | |
| Tray service | Menu IDs, tray events, popup position | |
| Credential cache | `trace!` hit, miss, replaced and cleared lines | Contents |
| Passphrase relay | Fixed `[MFA_PERF]` lines | The passphrase |

`IpcState` and `CredentialCache` never log message contents.

:::caution
All three listeners of `ipc_listener_service` log the full raw payload when an event does not parse as an `IpcMessage`: `error!("[IPC] Failed to parse rendered message: {} — payload: {}", ...)`, and the same for Background and for the tray (`[IPC tray] parse error`). This is an `error!`, printed even without `RUST_LOG`. A malformed message that carries a secret would be written to stderr.
:::

## Other JavaScript logs

- `fetchPolyfill.js` in Background logs the method and URL of each proxied request, and the status of the answer.
- `main-workspace.js` logs the length of the text written by its `navigator.clipboard.writeText` override, not the text.
- `externalLinkPolyfill.js` logs the URLs it opens.
- The isolation hook logs refused commands and event names with `console.error`.

## Checklist for new code

- Log the topic, a length or a count; never `message`, a body, a cookie value, a key or a passphrase.
- In Rust, put verbose traces behind `cfg!(debug_assertions)` (or `debug_service::trace_debug`) or at `debug!` or `trace!` level.
- In JavaScript, use `Logger` with a bracketed area tag (`Logger.debug("[IPCHandler]", ...)`), and `describeMessage` for any payload.
- Wrap a secret held by Rust in `Zeroizing` or derive `ZeroizeOnDrop`, and avoid `Debug` output of such types.

## Related

- [Private key and passphrase lifecycle](secrets-lifecycle.md)
- [Known limitations](known-limitations.md)
- [Conventions](../contributing/conventions.md)
