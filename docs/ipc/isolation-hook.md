---
title: Isolation hook and capabilities
sidebar_position: 12
---

# Isolation hook and capabilities

This page describes the two filters every IPC message passes in JS before it reaches Rust: the Tauri isolation hook and the capabilities of each webview.

## The isolation pattern

`src-tauri/tauri.conf.json` turns on the Tauri isolation pattern:

```json title="src-tauri/tauri.conf.json"
"security": {
  "pattern": {
    "use": "isolation",
    "options": { "dir": "../src/isolation" }
  },
  "csp": null
}
```

Tauri loads `src/isolation/index.html` in a sandboxed iframe of each webview. Every call from the page to the Tauri core goes through `window.__TAURI_ISOLATION_HOOK__` in `src/isolation/index.js` first. When the hook returns `null`, the call is dropped.

`main.rs` reads the isolation scheme from `context.pattern()` at startup and stores it in `NavigationState` (`set_isolation_schema`), so that the CSP can allow the iframe in `frame-src`.

## What the hook checks

The hook runs three checks, inside a `try` that blocks the message on any exception.

### 1. The command

Only four commands pass, held in a `Set` (not an array, to resist prototype pollution):

| Command | Used for |
|---|---|
| `plugin:event\|emit` | Sending an IPC message. |
| `plugin:event\|listen` | `IPCHandler.initListener`. |
| `plugin:event\|unlisten` | `IPCHandler.destroy`. |
| `plugin:opener\|open_url` | Opening allowed links in the system browser (Rendered). |

Any other command, such as a custom `invoke`, is blocked with `Isolation: Blocked command`.

### 2. The event name

For `emit`, `listen` and `unlisten`, `payload.payload.event` must be one of:

- `rendered-ipc-message`
- `background-ipc-message`
- `rendered-ipc-forward`
- `background-ipc-forward`

These match the constants of `src-tauri/src/config.rs`.

### 3. The envelope shape

For `emit`, the inner payload must:

- exist (not `undefined` or `null`);
- parse as JSON when it is a string;
- be a plain object, not `null`, not an array, not a primitive;
- have a `topic` that is a string and not blank after `trim()`.

Rust deserializes the envelope again with `serde` (`parse_ipc_payload`), so a message that passes the hook but does not fit `IpcMessage` is still refused.

:::note
The hook cannot see which webview sent a call: Tauri v2 does not pass the sender to it. The comment in `index.js` leaves sender checks to Rust. See [Rendered to Background](rendered-to-background.md) for what Rust checks.
:::

## Capabilities

Each webview has its own capability file in `src-tauri/capabilities/`:

| File | Windows | Permissions |
|---|---|---|
| `rendered-webview.json` | `main`, `rendered-webview` | `opener:default`, `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `rendered-webview`, `opener:allow-open-url` for `https://help.passbolt.com/*`, `https://www.passbolt.com/*` and `https://en.wikipedia.org/wiki/Phishing`. |
| `background-webview.json` | `background-webview` | `core:default`, `core:event:allow-listen` and `core:event:allow-emit` scoped to `background-webview`. No opener. |

## The CSP

The generated `index-<mode>.html` of each webview limits `connect-src` for IPC to the three event commands, as returned by `config::ipc_connect_src()`:

| Platform | Allowed IPC URLs |
|---|---|
| macOS, Linux | `ipc://localhost/plugin:event\|listen`, `ipc://localhost/plugin:event\|emit`, `ipc://localhost/plugin:event\|unlisten` |
| Windows | `https://ipc.localhost/plugin:event\|listen`, `https://ipc.localhost/plugin:event\|emit`, `https://ipc.localhost/plugin:event\|unlisten` |

The full CSP of each mode is described with the webviews.

## Related

- [Isolation](../architecture/isolation.md): what the isolation pattern is and why it encrypts
- [Traffic overview](overview.md)
- [Rendered to Background](rendered-to-background.md)
- [Webviews](../webviews/README.md)
- [Security](../security/README.md)
