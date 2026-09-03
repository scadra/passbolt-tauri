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
| Bridge filter | None, any script calls `chrome.webview.postMessage` | Isolation iframe (`src/isolation/index.js`), commands limited to `plugin:event` `emit`, `listen`, `unlisten` and `plugin:opener` `open_url`, event names limited to the six channels | **Improved** | Tauri exposes many commands; the hook keeps only what IPC needs. |
| Capabilities | Not applicable | `capabilities/background-webview.json` (no opener), `capabilities/rendered-webview.json` (opener scoped to three URL patterns), `capabilities/tray-popup.json` (opener scoped to two), the last two with `opener:default` | **Improved**, with a caveat | `opener:default` widens the scope; see [Security](../security/README.md). |
| Sender identity | Native: the `CoreWebView2` that posted, and its URL | The channel name, one global listener per channel (`ipc_listener_service::register_listeners`) | **Regressed (to confirm)** | Tauri events carry no sender, and the isolation hook lets every webview use the six channel names. |
| Topic whitelist | `AllowedTopics.IsTopicNameAllowed` + `RenderedTopic` list | `AllowedTopics::is_allowed` | **Changed** | Same idea. |
| Reserved topics | None | 22 topics refused from Rendered and from the tray popup | **Improved** | Rendered cannot send `passbolt.background.save-account`, `passbolt.auth.after-login`, `passbolt.background.store-passphrase`, `passbolt.http.fetch`... |
| Request IDs | Shared list, one-shot, no expiry | Per direction, one-shot, 30-minute TTL, responses claimed and sent back to the webview that asked; only Rendered may answer Background's prompts | **Improved** | No cross-direction or replayed answers, and the tray popup cannot answer a passphrase prompt. |
| Unknown topics | Dropped; `UnauthorizedTopicException` created but not thrown | Dropped with a `warn!` | **Changed** | |
| Input sanitizing | Regex removal of `<script>` and `require` in every JSON | Typed deserialization with `serde` | **Changed** | Regex stripping is not a security boundary and can corrupt data. |
| CSP | Per mode, see below | Per mode, see below | **Trade-off** | |
| Resource filter | `HttpService.IsResourceAllowed` per context and webview | None besides CSP | **Regressed** | No portable interception API in Tauri. |
| Background network | `connect-src` to the trusted domain and pwnedpasswords | `connect-src` to IPC and its own origin only | **Improved** | The key holder cannot exfiltrate over the network directly. |
| Navigation | Regex allow lists of pages and app routes | Own origin; MFA URLs on the trusted origin; Background own origin only | **Changed** | Origin-based instead of path-based. |
| Frame navigation | Guards written but never subscribed | `default-src 'none'`, `frame-src` only for the isolation iframe | **Improved** | The CSP covers it. |
| New windows | Always cancelled | `on_new_window` returns `Deny` | **Changed** | |
| External links | Three URL prefixes | Same three, plus capability scope | **Improved** | |
| WebView2 settings | Seven settings disabled | The same seven and four more (`apply_windows_settings`) | **Improved** | See below. |
| Devtools | Off in every build | Off in release on every OS; on Windows the native setting also turns them off in debug builds | **Changed** | Debug builds are for developers on macOS and Linux. |
| Duo MFA | Allowed, scoped to the Duo host seen during the flow | Not allowed | **Regressed** | Not ported. |
| Secrets in native memory | `string` | `Zeroizing` | **Improved** | |
| Passphrase hand-over | C# field, set to `null` after use | `AuthState`, `Zeroizing`, taken once | **Improved** | |
| Rotated key | Stored as received | OpenPGP packet checks before storing | **Improved** | |
| Clipboard | Excluded from history and roaming | Plain `arboard` write | **Regressed** on Windows | |
| App sandbox | UWP AppContainer, declared capabilities | Regular desktop process | **Regressed** | The UWP model sandboxes the process; Tauri relies on its own permission system. |
| Third webview | None | The tray popup: Rendered's restrictions (no network, no key, reserved topics refused), its own origin and capability, but no `on_navigation` nor `on_new_window` guard | **Changed** | A new surface that shows decrypted secrets and takes the passphrase; see [Desktop integration](../roadmap/desktop-integration.md). |
| Lock | Closing the window ends the app | The tray's **Lock** sends both webviews to the auth mode and clears the cookies; the credential cache stays | **Changed** | The window hides instead of quitting, so locking matters more. |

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

The tray popup, which the Windows app does not have, gets the Rendered CSP built for `AppMode::Tray`: `connect-src IPC ORIGIN` as in the auth and workspace modes, and `img-src BASE img/ data:`.

## WebView2 hardening

`src-tauri/src/services/webview_security.rs` applies the native settings of each engine, through
`harden()`, on the three webviews. On Windows, `apply_windows_settings` came with passbolt-desktop
and uses the `webview2-com` crate.

| Windows `CoreWebView2.Settings` | macOS (WKWebView) | Windows (WebView2) in Tauri | Linux |
|---|---|---|---|
| `AreDevToolsEnabled = false` | `.devtools(false)` in release | `SetAreDevToolsEnabled(false)` in every build, and `.devtools(false)` in release | `.devtools(false)` in release |
| `IsSwipeNavigationEnabled = false` | `setAllowsBackForwardNavigationGestures(false)` | `SetIsSwipeNavigationEnabled(false)` (`ICoreWebView2Settings6`) | Not set |
| `IsPasswordAutosaveEnabled = false` | Not applicable | `SetIsPasswordAutosaveEnabled(false)` (`ICoreWebView2Settings4`) | Not applicable |
| `AreHostObjectsAllowed = false` | Not applicable | `SetAreHostObjectsAllowed(false)` | Not applicable |
| `AreDefaultScriptDialogsEnabled = false` | Not applicable | `SetAreDefaultScriptDialogsEnabled(false)` | Not set |
| `AreDefaultContextMenusEnabled = false` | `WKContentView` method replaced | `SetAreDefaultContextMenusEnabled(false)`, plus JS (`browserSecurityPolyfill.js`) | JS only |
| `AreBrowserAcceleratorKeysEnabled = false` | JS (`browserSecurityPolyfill.js`) | `SetAreBrowserAcceleratorKeysEnabled(false)` (`ICoreWebView2Settings3`) | JS only |
| Not set | Magnification and link preview off | `SetIsZoomControlEnabled(false)`, `SetIsPinchZoomEnabled(false)`, `SetIsStatusBarEnabled(false)`, `SetIsGeneralAutofillEnabled(false)` | Not set |
| `NewWindowRequested` handled | `on_new_window` `Deny` on Rendered and Background; none on the tray popup | Same | Same |
| `IsWebMessageEnabled` per navigation | Not applicable | Not set | Not applicable |

Verdict on Windows: **Improved**, with three caveats:

- Each setter's result is discarded, and a settings interface missing from an old WebView2 runtime
  is skipped with a `debug` log, so a setting that did not apply does not show.
- If `harden()` fails, the window is shown anyway.
- `IsWebMessageEnabled` has no equivalent: the bridge stays on after a navigation to a remote
  page, such as the MFA pages, and Tauri's capabilities are what keeps that page from calling it.

Linux still has no native setting: `apply_linux_settings` only logs.

## Related

- [Windows app network, storage and security](windows-app-network-and-security.md)
- [What improved, what regressed](improvements-and-regressions.md)
- [Security of Passbolt Desktop](../security/README.md)
