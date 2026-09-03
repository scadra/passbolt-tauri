---
title: Content Security Policy
sidebar_position: 4
---

# Content Security Policy

Read the exact Content Security Policy each webview gets in each mode, and why each directive is there.

## Where the CSP comes from

Tauri's own CSP injection is off (`"csp": null` in `tauri.conf.json`). `ProtocolService::handle_webview_request` builds the policy for every `index-import.html`, `index-auth.html`, `index-workspace.html` and `index-tray.html` request with `local_folder_service::generate_csp` and sends it twice:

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
| `TR_BASE`, `TR_ORIGIN` | As `RV_BASE` and `RV_ORIGIN`, with `<TRAY_UUID>` | Same, with `<TRAY_UUID>` |
| `BG_BASE` | `passbolt://<BACKGROUND_UUID>.passbolt.localhost/apps/background-webview/` | `https://passbolt.<BACKGROUND_UUID>.passbolt.localhost/apps/background-webview/` |
| `BG_ORIGIN` | `passbolt://<BACKGROUND_UUID>.passbolt.localhost/` | `https://passbolt.<BACKGROUND_UUID>.passbolt.localhost/` |
| `IPC` | `ipc://localhost/plugin:event\|listen ipc://localhost/plugin:event\|emit ipc://localhost/plugin:event\|unlisten` | `https://ipc.localhost/plugin:event\|listen https://ipc.localhost/plugin:event\|emit https://ipc.localhost/plugin:event\|unlisten` |
| `ISOLATION` | `<ISOLATION_SCHEMA>://localhost` | `https://<ISOLATION_SCHEMA>.localhost` |
| `DOMAIN/` | The trusted domain of the account with a trailing `/`, for example `https://passbolt.example.com/`. Empty when no account is known. | Same |

The URL helpers are `config::browser_url`, `config::browser_origin`, `config::ipc_connect_src` and `config::isolation_frame_src`. `frame-src` is added only when the app runs with the isolation pattern, which is always the case in the shipped configuration.

## Rendered webview

`generate_rendered_csp` builds the policy of the visible UI. Its key property: `connect-src` never lists the Passbolt server.

| Directive | Import | Auth | Workspace |
|---|---|---|---|
| `default-src` | `'none'` | `'none'` | `'none'` |
| `base-uri` | `'none'` | `'none'` | `'none'` |
| `object-src` | `'none'` | `'none'` | `'none'` |
| `form-action` | `'none'` | `'none'` | `'none'` |
| `frame-src` | `ISOLATION` | `ISOLATION` | `ISOLATION` |
| `script-src` | `RV_BASE` | `RV_BASE` | `RV_BASE` |
| `style-src` | `'self' 'unsafe-inline' RV_BASEdist/themes/` | same | same |
| `font-src` | `RV_BASEfonts/` | same | same |
| `img-src` | `RV_BASEimg/` | `RV_BASEimg/ DOMAIN/` | `RV_BASEimg/ DOMAIN/ data: blob:` |
| `connect-src` | `IPC` | `IPC RV_ORIGIN` | `IPC RV_ORIGIN` |

What this means for the UI:

- No inline script and no `eval`: `script-src` has neither `'unsafe-inline'` nor `'unsafe-eval'`. Only bundles served from the webview's own `apps/rendered-webview/` path run, including `src/js/Stylesheet.js`, the stylesheet manager added to the HTML.
- No HTTP request to any server: `connect-src` lists the three Tauri event endpoints and, from the auth mode on, the webview's own origin.
- Images from the server are allowed from the auth mode on (avatars, logos), and `data:` and `blob:` images in the workspace only.
- `form-action 'none'` stops a form from posting anywhere, `base-uri 'none'` stops a `<base>` tag from redirecting relative URLs, `object-src 'none'` stops plugins.

## Tray popup

The popup is served as a Rendered page in `AppMode::Tray`, from its own UUID, so `generate_rendered_csp` builds its policy with `TR_BASE` (still the `apps/rendered-webview/` path) and `TR_ORIGIN`.

| Directive | Tray |
|---|---|
| `default-src`, `base-uri`, `object-src`, `form-action` | `'none'` |
| `frame-src` | `ISOLATION` |
| `script-src` | `TR_BASE` |
| `style-src` | `'self' 'unsafe-inline' TR_BASEdist/themes/` |
| `font-src` | `TR_BASEfonts/` |
| `img-src` | `TR_BASEimg/ data:`: no trusted domain, no `blob:` |
| `connect-src` | `IPC TR_ORIGIN` |

The page loads `dist/rendered-tray.js` and the stylesheet `ext_quickaccess.min.css`. No test covers this mode yet.

## Background webview

`generate_background_csp` builds the same policy in every mode: the mode only changes the bundle.

| Directive | Import, Auth and Workspace |
|---|---|
| `default-src` | `'none'` |
| `base-uri` | `'none'` |
| `object-src` | `'none'` |
| `form-action` | `'none'` |
| `frame-src` | `ISOLATION` |
| `script-src` | `BG_BASE` |
| `style-src` | `'unsafe-inline'` |
| `connect-src` | `IPC BG_ORIGIN` |

There is no `img-src` and no `font-src`: they fall back to `default-src 'none'`. `style-src 'unsafe-inline'` is there because the browser extension injects inline styles; the webview has no visible surface.

The Background webview cannot reach any HTTPS host either. Its `fetchPolyfill.js` replaces `window.fetch`: every `https://` URL (except `ipc.localhost`) is sent to Rust as `passbolt.http.fetch`, and Rust decides whether to make the request. See [Network access](network-access.md).

## Example

On macOS, the Rendered webview in workspace mode for `https://passbolt.example.com` gets this header (one line, split here for reading):

```text
default-src 'none'; base-uri 'none'; object-src 'none'; form-action 'none';
frame-src isolation-<ISOLATION_ID>://localhost;
script-src passbolt://<RENDERED_UUID>.passbolt.localhost/apps/rendered-webview/;
style-src 'self' 'unsafe-inline' passbolt://<RENDERED_UUID>.passbolt.localhost/apps/rendered-webview/dist/themes/;
font-src passbolt://<RENDERED_UUID>.passbolt.localhost/apps/rendered-webview/fonts/;
img-src passbolt://<RENDERED_UUID>.passbolt.localhost/apps/rendered-webview/img/ https://passbolt.example.com/ data: blob:;
connect-src ipc://localhost/plugin:event|listen ipc://localhost/plugin:event|emit ipc://localhost/plugin:event|unlisten passbolt://<RENDERED_UUID>.passbolt.localhost/
```

## The generated document

`generate_index_html` writes a minimal page: the CSP meta tag, a `<meta name="instance-uuid">` with the webview's UUID, a style rule that shrinks `#__tauri_isolation__` (the isolation iframe) to zero size, the stylesheet manager for Rendered, and a single `<script src>` pointing at the mode bundle, for example `RV_BASEdist/rendered-workspace.js`. There is no inline script.

:::note
The CSP `connect-src` lists only the three `plugin:event` endpoints. It does not list `plugin:opener|open_url`, which the isolation hook allows and `externalLinkPolyfill.js` calls. Whether the opener call reaches Rust then depends on Tauri's IPC transport, not on this policy.
:::

## Related

- [passbolt:// protocol hardening](protocol-hardening.md)
- [Webview isolation](webview-isolation.md)
- [Network access](network-access.md)
- [Webviews](../webviews/README.md)
