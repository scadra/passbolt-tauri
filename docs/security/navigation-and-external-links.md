---
title: Navigation and external links
sidebar_position: 10
---

# Navigation and external links

Learn where each webview may navigate, how the MFA pages of the server are let in, and which links open in the system browser.

## Navigation guards

The Rendered and Background webviews are built with an `on_navigation` callback that returns `true` to allow a navigation and `false` to cancel it. Both are in `src-tauri/src/services/navigation_service.rs`. The tray popup has none, see [below](#the-tray-popup).

### Background: its own origin only

`background_navigation_starting` allows a URL only if it starts with the Background origin, `webview_service::build_origin(background_uuid)`, for example `passbolt://<BACKGROUND_UUID>.passbolt.localhost/`. Everything else is refused and logged with `Background blocked`. The origin ends with `/`, so a look-alike host cannot pass the prefix check.

### Rendered: its own origin, then MFA only

`rendered_navigation_starting` decides in this order:

```mermaid
flowchart TD
  A["Rendered navigation to URL"] --> B{"starts with the Rendered origin?"}
  B -- yes --> OK1["Allow"]
  B -- no --> C{"MFA active and URL is an MFA URL of the trusted domain?"}
  C -- no --> D{"path ends with /auth/login?"}
  D -- yes --> L["auth_service::handle_session_expiry, refuse"]
  D -- no --> X["Refuse"]
  C -- yes --> E{"MFA completed: root URL of the trusted domain?"}
  E -- yes --> M["auth_service::handle_mfa_completed, refuse"]
  E -- no --> OK2["Allow"]
```

- A refused navigation whose path ends with `/auth/login` means the server ended the session: Rust logs the user out.
- External URLs are allowed only while `NavigationState::mfa_active` is true, and only if `mfa_service::is_mfa_url` accepts them.

## The MFA exception

When Background reports `passbolt.auth.redirect-to-mfa`, `auth_service::require_mfa`:

1. caches the passphrase, marks the account as signed in, and hides the tray popup;
2. copies the session cookies into the Rendered webview with `inject_cookies_into_webview`;
3. sets `mfa_active` to true;
4. navigates the Rendered webview to `mfa_service::build_mfa_url`: `DOMAIN/mfa/verify/PROVIDER?redirect=/`.

The Rendered webview then shows the server's own MFA page, under the server's own CSP.

| Function | Accepts |
|---|---|
| `mfa_service::is_mfa_url` | A URL on the trusted origin (`is_trusted_origin`) whose path starts with `/mfa/verify/`, or the completion URL |
| `mfa_service::has_mfa_completed` | A URL on the trusted origin whose path is `/` or empty |

When the server redirects to its root, the guard refuses that navigation and calls `auth_service::handle_mfa_completed`. The same function also runs, through `handle_mfa_completed_from_page_load`, from `on_page_load(Finished)` if the root page loads. It sets `mfa_active` to false, navigates Background to the workspace, and copies the cookies back into `CookieState` on an async task. The Rendered webview goes to the workspace when Background is ready (see [Secrets lifecycle](secrets-lifecycle.md)). `NavigationState::reset_ready_flags`, called on every mode change, also sets `mfa_active` to false.

## New windows and external links

Neither Rendered nor Background may open a window: both builders return `NewWindowResponse::Deny` from `on_new_window`.

For the Rendered webview, `handle_new_window_requested` first checks the URL against two lists and, if it matches, opens it in the system browser with the opener plugin:

| List | Entries | Match |
|---|---|---|
| `ALLOWED_EXTERNAL_PREFIXES` | `https://help.passbolt.com/`, `https://www.passbolt.com/` | Prefix |
| `ALLOWED_EXTERNAL_EXACT` | `https://en.wikipedia.org/wiki/Phishing` | Exact |

Any other URL is logged as `Blocked new window request` and dropped. The Background builder does not call the opener at all.

### The JavaScript side

The Rendered webview's `externalLinkPolyfill.js`, imported in every Rendered entry point, catches external links before the native handler:

- it replaces `window.open` for `http:` and `https:` URLs on another host, and returns a stub window object;
- it intercepts clicks on `<a>` elements in the capture phase;
- in both cases it calls `openUrl` from `@tauri-apps/plugin-opener`, which the isolation hook lets through as `plugin:opener|open_url`.

That command is governed by the `rendered-webview` capability: `opener:allow-open-url` scoped to the same three URLs as above. The capability also lists `opener:default`, which in `tauri-plugin-opener` 2.5.3 includes `allow-default-urls` (`http://*`, `https://*`, `mailto:*`, `tel:*`) and `allow-reveal-item-in-dir`. Tauri merges the scopes of the permissions granted to a window, so the narrow scope is not the only one that applies. See [Known limitations](known-limitations.md).

## The tray popup

`webview_service::create_tray_popup` sets no `on_navigation`, no `on_new_window` and no `on_page_load` callback. The popup is not held to its origin by Rust: what keeps it there is its CSP (`form-action 'none'`, `base-uri 'none'`, scripts from its own path only) and the JavaScript of `ExtQuickAccess`. New window requests get the platform's default behaviour.

The popup opens pages in two ways:

| Way | Where | Scope |
|---|---|---|
| `passbolt.tabs.open-website-getting-started-page` | `rendered_handlers::handle_open_getting_started` | Rust opens `https://www.passbolt.com/start` itself, with the opener plugin; capabilities do not apply to Rust calls. |
| `plugin:opener\|open_url` from the popup's JavaScript | `tray-popup` capability | `opener:allow-open-url` for `https://help.passbolt.com/*` and `https://www.passbolt.com/*`, plus everything `opener:default` grants. |

`passbolt.tabs.open-trusted-domain` opens nothing: it shows the main window, where the MFA page is. `index-tray.js` does not load `externalLinkPolyfill.js`, so a link in the popup is not routed to the opener by the app's own code.

## Other native side effects

### Downloads

`passbolt.background.download-file` (reserved) carries `{filename, content}`, where `content` is a data URL. `download_service::download_from_ipc` parses it and `download` decodes the base64 part and writes the file straight to the user's Downloads folder (`dirs::download_dir()`), without a dialog.

| Protection | How |
|---|---|
| Path traversal | `sanitize_filename` keeps only `Path::file_name()`, removes `..`, and falls back to `download` |
| No overwrite | `unique_path` appends ` (1)` to ` (99)` on a name clash |

There is no size limit on `content`, and after 99 clashes the last candidate is the original path, which is then overwritten.

### Clipboard

`passbolt.clipboard.copy` and `passbolt.background.clipboard-set-text`, when sent by Background, go to `clipboard_service::write_from_ipc`, which calls `write_to_clipboard` (`arboard`). The secret goes from Background to Rust to the OS clipboard and never through the Rendered webview. An empty text is refused; the log line gives the length only.

There is no size limit and no automatic clearing of the clipboard after a delay.

`passbolt.clipboard.copy` is not reserved: when Rendered or the tray popup sends it, `RenderedTopicService` forwards it to Background like any other topic; only Background's copy reaches the native handler. `passbolt.background.clipboard-set-text` is reserved.

## Related

- [Network access](network-access.md)
- [Webview isolation](webview-isolation.md)
- [Known limitations](known-limitations.md)
- [Services](../services/README.md)
