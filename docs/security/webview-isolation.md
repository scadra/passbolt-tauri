---
title: Webview isolation
sidebar_position: 3
---

# Webview isolation

See how the three webviews are kept apart: the Tauri isolation pattern, the capabilities, the IPC channels and the native hardening applied before a webview is shown.

## Layers at a glance

| Layer | Where | What it does |
|---|---|---|
| Isolation pattern | `src-tauri/tauri.conf.json`, `src/isolation/index.js` | Every IPC call from a webview passes through a sandboxed iframe that can drop it. |
| Capabilities | `src-tauri/capabilities/*.json` | Grant each webview label its Tauri permissions. |
| Unique origins | `NavigationState`, `local_folder_service.rs` | Each webview gets a random UUID host, so no two share an origin. |
| One channel per webview | `src-tauri/src/services/ipc_listener_service.rs` | One Rust listener per event name: `rendered-ipc-message`, `tray-ipc-message`, `background-ipc-message`. |
| Native hardening | `src-tauri/src/services/webview_security.rs` | Disable browser features on the platform webview. |
| JS hardening | `apps/*/src/polyfill/browserSecurityPolyfill.js` | Block browser shortcuts and the native context menu. |
| Builder settings | `src-tauri/src/services/webview_service.rs` | DevTools in debug builds only, hidden until hardened, new windows denied for Rendered and Background. |

## The isolation pattern

`tauri.conf.json` turns on the isolation pattern and disables Tauri's own CSP injection, because Rust writes the CSP itself (see [Content Security Policy](content-security-policy.md)):

```json title="src-tauri/tauri.conf.json"
"security": {
  "pattern": {
    "use": "isolation",
    "options": { "dir": "../src/isolation" }
  },
  "csp": null
}
```

Both `tauri` and `tauri-build` are compiled with the `isolation` feature. At startup, `main.rs` reads the generated isolation scheme from `context.pattern()` (`Pattern::Isolation { schema, .. }`) and stores it with `NavigationState::set_isolation_schema`. `ProtocolService` uses it to add a `frame-src` directive so the isolation iframe may load.

### The isolation hook

`src/isolation/index.js` defines `window.__TAURI_ISOLATION_HOOK__`. It runs inside the isolation iframe for every IPC call of every webview and returns either the payload (allowed) or `null` (dropped). Any exception also drops the call.

| Check | Rule |
|---|---|
| Command whitelist | Only `plugin:event\|emit`, `plugin:event\|listen`, `plugin:event\|unlisten` and `plugin:opener\|open_url`. Uses `Set.has`, not `Array.includes`, to resist prototype pollution. |
| Event names for `listen` / `unlisten` | `payload.payload.event` must be one of `rendered-ipc-message`, `background-ipc-message`, `rendered-ipc-forward`, `background-ipc-forward`, `tray-ipc-message`, `tray-ipc-forward`. |
| Event names for `emit` | Same six names. |
| Envelope shape for `emit` | `payload.payload.payload` must exist, parse as JSON if it is a string, be a plain object (not `null`, not an array) and carry a non-empty, non-whitespace `topic` string. |

```js title="src/isolation/index.js (excerpt)"
const allowedCommands = new Set([
    'plugin:event|emit',
    'plugin:event|listen',
    'plugin:event|unlisten',
    'plugin:opener|open_url',
]);
if (!allowedCommands.has(payload.cmd)) {
    console.error('Isolation: Blocked command:', payload.cmd);
    return null;
}
```

Because of this hook, the `debug_ping` command registered in `main.rs` through `invoke_handler` cannot be reached from a webview.

:::note
The hook does not know which webview sent the call: Tauri does not pass the sender to the isolation hook. Every webview may emit and listen on all six channel names. A comment at the end of the hook says sender separation is done in Rust with `webview.listen()`; the code no longer does that, see below.
:::

## Capabilities

Each webview label has its own capability file.

| Capability | Windows | Permissions |
|---|---|---|
| `rendered-webview` | `main`, `rendered-webview` | `core:default`, `opener:default`, `core:event:allow-listen`, `core:event:allow-emit`, `opener:allow-open-url` scoped to `https://help.passbolt.com/*`, `https://www.passbolt.com/*` and `https://en.wikipedia.org/wiki/Phishing` |
| `tray-popup` | `tray-popup` | `core:default`, `opener:default`, `core:event:allow-listen`, `core:event:allow-emit`, `opener:allow-open-url` scoped to `https://help.passbolt.com/*` and `https://www.passbolt.com/*` |
| `background-webview` | `background-webview` | `core:default`, `core:event:allow-listen`, `core:event:allow-emit`. No opener permission. |

The `allow` objects attached to the two event permissions list a `windows` field. The event plugin's `emit` and `listen` commands in Tauri 2.10.3 take no command scope, so these objects restrict nothing; the restriction comes from the capability's `windows` list. The `main` label in the Rendered capability matches no window the app creates.

## Unique origins

`NavigationState::default()` generates three `uuid::Uuid::new_v4()` values per run, `rendered_uuid`, `background_uuid` and `tray_uuid`. Each webview loads from its own host:

| Platform | Rendered origin | Background origin | Tray popup origin |
|---|---|---|---|
| macOS, Linux | `passbolt://<RENDERED_UUID>.passbolt.localhost/` | `passbolt://<BACKGROUND_UUID>.passbolt.localhost/` | `passbolt://<TRAY_UUID>.passbolt.localhost/` |
| Windows | `https://passbolt.<RENDERED_UUID>.passbolt.localhost/` | `https://passbolt.<BACKGROUND_UUID>.passbolt.localhost/` | `https://passbolt.<TRAY_UUID>.passbolt.localhost/` |

The suffix is `.passbolt.localhost` (`config::DOMAIN_SUFFIX`): on Windows only `*.localhost` hosts are secure contexts in Chromium, which `crypto.subtle` and the isolation bridge need. The UUIDs never change during a run, so the same-origin policy keeps the pages, their storage and their DOM apart. The tray popup reads the Rendered assets, but from its own origin, so its storage is not the main window's. See [passbolt:// protocol hardening](protocol-hardening.md).

## IPC channels

`ipc_listener_service::register_listeners` registers one listener per channel with `app.listen()`, once, at setup:

| Event | Handler | Origin tag |
|---|---|---|
| macOS, Linux | `passbolt://<RENDERED_UUID>.passbolt.localhost/` | `passbolt://<BACKGROUND_UUID>.passbolt.localhost/` |
| Windows | `https://passbolt.<RENDERED_UUID>.passbolt.localhost/` | `https://passbolt.<BACKGROUND_UUID>.passbolt.localhost/` |

The suffix is `.passbolt.localhost` (`config::DOMAIN_SUFFIX`), not `.passbolt.local`: on Windows only `*.localhost` hosts are secure contexts in Chromium, which `crypto.subtle` and the isolation bridge need. The UUIDs never change during a run, so the same-origin policy of the platform webview keeps the two pages, their storage and their DOM apart. See [passbolt:// protocol hardening](protocol-hardening.md).

## Per-webview IPC listeners

`ipc_listener_service::register_rendered_listener` and `register_background_listener` use `webview.listen()` rather than `app.listen()`:

| Listener | Event | Handler |
|---|---|---|
| Registered on the Rendered window | `rendered-ipc-message` | `RenderedTopicService::handle` |
| Registered on the Background window | `background-ipc-message` | `BackgroundTopicService::handle` |

The intent, stated in the module comment, is that only the Rendered webview can feed `RenderedTopicService` and only the Background webview can feed `BackgroundTopicService`.

:::caution
In Tauri 2.10.3, the JavaScript `emit()` reaches Rust through the `plugin:event|emit` command, which calls `app.emit()` and carries no sender. `Listeners::emit` then calls every Rust handler registered for that event name, whatever target it was registered with. The listener registered with `webview.listen()` is therefore not a source filter. See [Known limitations](known-limitations.md).
:::

## Native hardening

`webview_service::create_webviews` builds each webview with `visible(false)`, calls `webview_security::harden()`, registers the IPC listener, then shows it. The Background webview is never shown.

| Setting | How | macOS | Windows | Linux |
|---|---|---|---|---|
| DevTools | `.devtools(cfg!(debug_assertions))` on the builder | Release: off | Release: off | Release: off |
| New windows | `.on_new_window(...)` returns `NewWindowResponse::Deny` | Yes | Yes | Yes |
| Swipe back/forward | `setAllowsBackForwardNavigationGestures(false)` | Yes | Not yet | Not yet |
| Pinch-to-zoom | `setAllowsMagnification(false)` | Yes | Not yet | Not yet |
| Force-touch link preview | `setAllowsLinkPreview(false)` | Yes | Not yet | Not yet |
| Native context menu | `class_replaceMethod` on `WKContentView` for `menuForEvent:` and `willOpenMenu:withEvent:`, once, behind a `std::sync::Once` | Yes | Not yet | Not yet |

`apply_windows_settings` and `apply_linux_settings` only log a debug line. The module lists the WebView2 settings still to apply: `SetIsSwipeNavigationEnabled`, `SetIsPasswordAutosaveEnabled`, `SetAreHostObjectsAllowed`, `SetAreDefaultScriptDialogsEnabled`, `SetAreDefaultContextMenusEnabled` and `SetAreBrowserAcceleratorKeysEnabled`, all to `false`.

If `harden()` fails, `create_webviews` logs the error and shows the webview anyway.

## JavaScript hardening

`browserSecurityPolyfill.js` is identical in both apps and is imported by every entry point (`index-import.js`, `index-auth.js`, `index-workspace.js`).

| Blocked | Keys |
|---|---|
| Reload | `meta+r`, `ctrl+r`, `meta+shift+r`, `ctrl+shift+r`, `F5` |
| View source | `meta+u`, `ctrl+u` |
| Find | `meta+f`, `ctrl+f`, `meta+g`, `ctrl+g`, `meta+shift+g`, `ctrl+shift+g`, `F3` |
| Print | `meta+p`, `ctrl+p` |
| Open file | `meta+o`, `ctrl+o` |
| Downloads | `meta+j`, `ctrl+j` |
| Context menu key | `F10` |
| Native context menu | Every `contextmenu` event, in the capture phase |

The listener runs in the capture phase and calls `preventDefault()` and `stopImmediatePropagation()`. Copy, paste, cut, select all, undo, redo and Tab stay available. The styleguide's own React context menus still open because they render from their `onContextMenu` handler.

## Related

- [Isolation](../architecture/isolation.md): the two meanings of isolation, explained from the start
- [Content Security Policy](content-security-policy.md)
- [IPC whitelisting and response interception](ipc-whitelisting.md)
- [Navigation and external links](navigation-and-external-links.md)
- [Known limitations](known-limitations.md)
- [Webviews](../webviews/README.md)
