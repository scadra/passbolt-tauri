---
title: Security model compared
sidebar_position: 8
---

# Security model compared

Compare how the Windows app and Passbolt Desktop protect the private key, the passphrase and the bridge between the webviews, control by control, with what Tauri added and what it still has to port.

## Same trust model

Both apps rest on the same split, inherited from the Windows app:

| Party | Holds | Can reach the server | Trust |
|---|---|---|---|
| Rendered webview | Nothing secret beyond what the user types | No | Lowest: it shows server-provided data next to the UI |
| Background webview | The armored private key, the passphrase for the session | Windows: through the C# proxy and directly for pwnedpasswords. Tauri: only through Rust | Medium |
| Native layer | The keyring entries, the cookies, the routing | Yes | Highest |

What changed is how much the native layer trusts each webview. The Windows app trusted any whitelisted topic from either side; Tauri distinguishes the sender.

## Controls side by side

| Control | Previous Windows app | Tauri | Verdict | Why |
|---|---|---|---|---|
| Bridge filter | None, any script calls `chrome.webview.postMessage` | Isolation iframe (`src/isolation/index.js`), commands limited to `plugin:event` `emit`, `listen`, `unlisten` and `plugin:opener` `open_url`, event names limited to the four channels | **Improved** | Tauri exposes many commands; the hook keeps only what IPC needs. |
| Capabilities | Not applicable | `capabilities/background-webview.json` (no opener), `capabilities/rendered-webview.json` (opener scoped to three URL patterns, plus `opener:default`) | **Improved**, with a caveat | `opener:default` widens the scope; see [Security](../security/README.md). |
| Sender identity | Native: the `CoreWebView2` that posted, and its URL | Event name with per-window listeners | **Regressed (to confirm)** | Tauri events carry no sender; the security pages describe a suspected bypass. |
| Topic whitelist | `AllowedTopics.IsTopicNameAllowed` + `RenderedTopic` list | `AllowedTopics::is_allowed` | **Changed** | Same idea. |
| Reserved topics | None | 22 topics refused from Rendered | **Improved** | Rendered cannot send `passbolt.background.save-account`, `passbolt.auth.after-login`, `passbolt.background.store-passphrase`, `passbolt.http.fetch`... |
| Request IDs | Shared list, one-shot, no expiry | Per direction, one-shot, 30-minute TTL, responses claimed | **Improved** | No cross-direction or replayed answers. |
| Unknown topics | Dropped; `UnauthorizedTopicException` created but not thrown | Dropped with a `warn!` | **Changed** | |
| Input sanitizing | Regex removal of `<script>` and `require` in every JSON | Typed deserialization with `serde` | **Changed** | Regex stripping is not a security boundary and can corrupt data. |
| CSP | Per mode, see below | Per mode, see below | **Trade-off** | |
| Resource filter | `HttpService.IsResourceAllowed` per context and webview | None besides CSP | **Regressed** | No portable interception API in Tauri. |
| Background network | `connect-src` to the trusted domain and pwnedpasswords | `connect-src` to IPC and its own origin only | **Improved** | The key holder cannot exfiltrate over the network directly. |
| Navigation | Regex allow lists of pages and app routes | Own origin; MFA URLs on the trusted origin; Background own origin only | **Changed** | Origin-based instead of path-based. |
| Frame navigation | Guards written but never subscribed | `default-src 'none'`, `frame-src` only for the isolation iframe | **Improved** | The CSP covers it. |
| New windows | Always cancelled | `on_new_window` returns `Deny` | **Changed** | |
| External links | Three URL prefixes | Same three, plus capability scope | **Improved** | |
| WebView2 settings | Seven settings disabled | None on Windows yet | **Regressed** | See below. |
| Devtools | Off in every build | Off in release, open in debug | **Changed** | Debug builds are for developers. |
| Duo MFA | Allowed, scoped to the Duo host seen during the flow | Not allowed | **Regressed** | Not ported. |
| Secrets in native memory | `string` | `Zeroizing` | **Improved** | |
| Passphrase hand-over | C# field, set to `null` after use | `AuthState`, `Zeroizing`, taken once | **Improved** | |
| Rotated key | Stored as received | OpenPGP packet checks before storing | **Improved** | |
| Clipboard | Excluded from history and roaming | Plain `arboard` write | **Regressed** on Windows | |
| App sandbox | UWP AppContainer, declared capabilities | Regular desktop process | **Regressed** | The UWP model sandboxes the process; Tauri relies on its own permission system. |

## CSP, page by page

`DOMAIN/` is the trusted domain with a trailing slash. `BASE` is the Tauri asset base, `passbolt://UUID.passbolt.localhost/apps/rendered-webview/` (or `background-webview`), on Windows `https://passbolt.UUID.passbolt.localhost/apps/...`. `IPC` is the three `ipc://localhost/plugin:event...` URLs (`https://ipc.localhost/...` on Windows). `ORIGIN` is the webview's own origin.

| Directive | Windows Rendered | Tauri Rendered |
|---|---|---|
| Common | `default-src 'none'; form-action 'none'; base-uri 'none'` | Same, plus `object-src 'none'` and `frame-src` for the isolation iframe |
| `script-src` | `https://rendered.dist/Rendered/` | `BASE` |
| `style-src` | `https://rendered.dist/Rendered/dist/themes/` and `style-src-attr 'unsafe-inline'` | `'self' 'unsafe-inline' BASE` + `dist/themes/` |
| `font-src` | `https://rendered.dist/Rendered/fonts/` | `BASE` + `fonts/` |
| `img-src` import | `.../Rendered/img/` | `BASE` + `img/` |
| `img-src` auth | `.../img/ DOMAIN/` | `BASE` + `img/ DOMAIN/` |
| `img-src` workspace | `.../img/ DOMAIN/ data: blob:` | `BASE` + `img/ DOMAIN/ data: blob:` |
| `connect-src` import | none | `IPC` |
| `connect-src` auth, workspace | `https://rendered.dist/Rendered/dist/locales/` | `IPC ORIGIN` |

| Directive | Windows Background | Tauri Background |
|---|---|---|
| Common | `default-src 'none'; form-action 'none'; base-uri 'none'` | Same, plus `object-src 'none'` and `frame-src` for isolation |
| `script-src` | `https://background.dist/Background/` | `BASE` |
| `style-src` | none | `'unsafe-inline'` |
| `connect-src` import | `.../Background/dist/locales/` | `IPC ORIGIN` |
| `connect-src` auth | `.../locales/ DOMAIN/` | `IPC ORIGIN` |
| `connect-src` workspace | `.../locales/ DOMAIN/ https://api.pwnedpasswords.com` | `IPC ORIGIN` |

Verdict: **Trade-off**. Tauri removes the server and pwnedpasswords from Background's `connect-src` and adds `object-src 'none'`, but allows inline `style` elements in both webviews, which Windows limited to style attributes in Rendered and did not allow at all in Background.

## WebView2 hardening still to port

`src-tauri/src/services/webview_security.rs` maps each Windows setting to its Tauri equivalent. Status today:

| Windows `CoreWebView2.Settings` | macOS (WKWebView) | Windows (WebView2) in Tauri | Linux |
|---|---|---|---|
| `AreDevToolsEnabled = false` | `.devtools(false)` in release | `.devtools(false)` in release | Same |
| `IsSwipeNavigationEnabled = false` | `setAllowsBackForwardNavigationGestures(false)` | Not set | Not set |
| `IsPasswordAutosaveEnabled = false` | Not applicable | Not set | Not applicable |
| `AreHostObjectsAllowed = false` | Not applicable | Not set | Not applicable |
| `AreDefaultScriptDialogsEnabled = false` | Not applicable | Not set | Not set |
| `AreDefaultContextMenusEnabled = false` | `WKContentView` method replaced | JS only (`browserSecurityPolyfill.js`) | JS only |
| `AreBrowserAcceleratorKeysEnabled = false` | JS (`browserSecurityPolyfill.js`) | JS only | JS only |
| `NewWindowRequested` handled | `on_new_window` `Deny` | Same | Same |
| `IsWebMessageEnabled` per navigation | Not applicable | Not set | Not applicable |

The JavaScript polyfill can be bypassed by a script that runs before it or removes its listeners; the native settings cannot. Porting `apply_windows_settings` is the most direct way to recover the Windows app's level.

## Related

- [Windows app network, storage and security](windows-app-network-and-security.md)
- [What improved, what regressed](improvements-and-regressions.md)
- [Security of Passbolt Desktop](../security/README.md)
