
Tauri's capability system is the permission layer that controls which Tauri APIs each webview can call. It sits below CSP (which controls what the browser engine can fetch) and above the isolation hook (which filters individual commands before they reach Rust). A capability defines: which windows it applies to, which Tauri plugins are available, and what restrictions apply to each permission.

Capabilities are declared as JSON files in `src-tauri/capabilities/` and compiled into the binary at build time. They cannot be changed at runtime.

**No shell access by default.** Tauri ships with `plugin:shell` as a separate opt-in plugin. It is not listed in any capability file in this project, which means neither webview can execute shell commands, spawn processes, or run scripts on the host OS. This is deliberate: JS code running inside either webview has no path to the system shell — not through the isolation hook (which only whitelists `plugin:event` and `plugin:opener`), and not through capabilities (which never grant `shell:*`). Any attempt by JS to call `shell.execute()` or equivalent is rejected at the capability layer before it reaches Rust.

---

## rendered-webview.json

```json
{
  "identifier": "rendered-webview",
  "windows": ["main", "rendered-webview"],
  "permissions": [
    "opener:default",
    "core:default",
    "core:event:allow-listen",
    "core:event:allow-emit",
    "opener:allow-open-url"  // URL-restricted
  ]
}
```

### Permissions

**`core:default`** — grants the baseline Tauri core API surface (window management, app info, etc.). This is the minimum required for any webview to function.

**`core:event:allow-listen`** — allows JS to call `listen()` on Tauri events. Scoped to the `rendered-webview` window: the Rendered webview can only listen to events emitted to itself, not to the Background webview's events.

**`core:event:allow-emit`** — allows JS to call `emit()` to send Tauri events. Scoped to `rendered-webview`. Combined with the isolation hook's event name whitelist, only `rendered-ipc-message` and `rendered-ipc-forward` can be emitted.

**`opener:default`** — enables the `tauri-plugin-opener` plugin, which allows opening URLs and files in the OS default application (browser, file manager, etc.).

**`opener:allow-open-url`** — restricts which URLs the opener plugin is allowed to open. Hard whitelist:

```
https://help.passbolt.com/*
https://www.passbolt.com/*
https://en.wikipedia.org/wiki/Phishing
```

Any call to `opener.openUrl()` with a URL not matching one of these patterns is rejected by Tauri before it reaches the OS. This prevents a compromised dependency from opening arbitrary URLs in the system browser.

---

## background-webview.json

```json
{
  "identifier": "background-webview",
  "windows": ["background-webview"],
  "permissions": [
    "core:default",
    "core:event:allow-listen",
    "core:event:allow-emit"
  ]
}
```

**Windows:** `background-webview` only. The Background webview has no access to the `main` window's API surface.

### Permissions

**`core:default`** — same baseline as Rendered.

**`core:event:allow-listen`** — scoped to `background-webview`. Background JS can only listen to events targeted at itself.

**`core:event:allow-emit`** — scoped to `background-webview`. Same constraint as listen.

**No `opener` permission.** The Background webview cannot open any URL in the system browser. It has no visible UI and no legitimate reason to open external links.

---

## What capabilities do not cover

Capabilities control **which Tauri plugin APIs** are reachable. They do not:

- Control what the browser engine can fetch (that is CSP — [[02 - CSP]])
- Validate the content of IPC messages (that is the isolation hook — [[01- Isolation Pattern]])
- Restrict navigation to external URLs (that is the navigation guard in `navigation_service.rs`)

All four layers are independent and additive. Disabling one does not disable the others.

---

## Relationship to the isolation hook

The isolation hook (`src/isolation/index.js`) runs inside the webview, before a command reaches the capability check. The capability check runs in Rust, after the command has passed the isolation hook.

```
JS calls Tauri API
    ↓
Isolation hook — command whitelist, event name whitelist, payload shape
    ↓
Tauri core — capability check (is this window allowed to call this API?)
    ↓
Plugin handler in Rust
```

A command blocked by the isolation hook never reaches the capability check. A command allowed by the isolation hook but not listed in the capability is rejected by Tauri core. Both checks must pass.
