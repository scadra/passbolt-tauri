---
title: Content Security Policy
sidebar_position: 4
---

# Content Security Policy

Read the exact Content Security Policy each webview gets in each mode, and why each directive is there.

## Where the CSP comes from

Tauri's own CSP injection is off (`"csp": null` in `tauri.conf.json`). `ProtocolService::handle_webview_request` builds the policy for every `index-import.html`, `index-auth.html` and `index-workspace.html` request with `local_folder_service::generate_csp` and sends it twice:

| Channel | Why |
|---|---|
| `Content-Security-Policy` HTTP response header | Authoritative, applies before any byte of the document is parsed. |
| `<meta http-equiv="Content-Security-Policy">` in the generated HTML | Same value, a second copy inside the document. |

The index response also carries `Cache-Control: no-cache, no-store, must-revalidate`, so a mode change always gets a fresh policy. The policy is generated per request from `AppState`: the webview's UUID, the mode and the trusted domain at that moment.

## Placeholders used on this page

| Placeholder | macOS and Linux | Windows |
|---|---|---|
| `RV_BASE` | `passbolt://<RENDERED_UUID>.passbolt.localhost/apps/rendered-webview/` | `https://passbolt.<RENDERED_UUID>.passbolt.localhost/apps/rendered-webview/` |
| `RV_ORIGIN` | `passbolt://<RENDERED_UUID>.passbolt.localhost/` | `https://passbolt.<RENDERED_UUID>.passbolt.localhost/` |
| `BG_BASE` | `passbolt://<BACKGROUND_UUID>.passbolt.localhost/apps/background-webview/` | `https://passbolt.<BACKGROUND_UUID>.passbolt.localhost/apps/background-webview/` |
| `BG_ORIGIN` | `passbolt://<BACKGROUND_UUID>.passbolt.localhost/` | `https://passbolt.<BACKGROUND_UUID>.passbolt.localhost/` |
| `IPC` | `ipc://localhost/plugin:event\|listen ipc://localhost/plugin:event\|emit ipc://localhost/plugin:event\|unlisten` | `https://ipc.localhost/plugin:event\|listen https://ipc.localhost/plugin:event\|emit https://ipc.localhost/plugin:event\|unlisten` |
| `ISOLATION` | `<ISOLATION_SCHEMA>://localhost` | `https://<ISOLATION_SCHEMA>.localhost` |
| `DOMAIN/` | The trusted domain of the account with a trailing `/`, for example `https://passbolt.example.com/`. Empty when no account is known. | Same |

The URL helpers are `config::browser_url`, `config::browser_origin`, `config::ipc_connect_src` and `config::isolation_frame_src`. `frame-src` is added only when the app runs with the isolation pattern, which is always the case in the shipped configuration.
