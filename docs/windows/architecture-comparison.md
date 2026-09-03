---
title: Side-by-side comparison
sidebar_position: 5
---

# Side-by-side comparison

Compare the previous Windows app and Passbolt Desktop aspect by aspect, with the reason for each change and a verdict.

The verdicts are defined in [From the Windows app](README.md): **Improved**, **Changed**, **Trade-off**, **Regressed**. Windows paths are in `passbolt-windows`, Tauri paths in this repository.

## The architecture that did not change

Both apps share the same skeleton, and that is the main thing the port kept:

```mermaid
flowchart LR
  RV["Rendered webview: React UI, no network, no key"]
  N["Native layer: C# then Rust"]
  BG["Background webview: browser extension + OpenPGP.js, holds the key"]
  OS[("OS secret store")]
  S[("Passbolt server")]
  RV -- "topic messages" --> N
  N -- "topic messages" --> BG
  BG -- "topic messages" --> N
  N -- "topic messages" --> RV
  N --- OS
  N -- "HTTPS on behalf of Background" --> S
```

- Two webviews, one visible and one hidden, never talking directly. Tauri adds a third, the tray quick access popup, which talks to Background through Rust as Rendered does.
- Topics named `passbolt.AREA.VERB`, a whitelist, and responses whose topic is the request ID.
- Three modes, `import`, `auth` and `workspace`, each with its own pair of bundles and its own CSP.
- The same two secret entries, `account-metadata` and `account-secret`, in the OS store.
- The same JavaScript apps, polyfills and desktop controllers (see [JavaScript code reused](webview-code-reuse.md)).

## The big table

| Aspect | Previous Windows app | Passbolt Desktop (Tauri) | Why it changed | Verdict |
|---|---|---|---|---|
| Platforms | Windows 10 and 11 only | macOS, Windows, Linux | The goal of the port: one desktop app for every OS. | **Improved** |
| Native language and runtime | C# on UWP (.NET Native), XAML `Page` | Rust on Tauri v2 (`src-tauri/`) | Tauri is cross-platform; Rust gives memory safety and a small binary (`opt-level = "s"`, `lto`). Cost: a new language for the team. | **Changed** |
| Webview engine | WebView2 (Chromium) | WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux | Imposed by Tauri's `wry`. Three engines mean three sets of quirks: the Tauri code buffers messages until the page is loaded to avoid WKWebView main-thread deadlocks (`handlers::forward_to_rendered`). | **Trade-off** |
| Window | One XAML `Page`, two `WebView2` controls in a `Grid` | Three Tauri windows: Rendered visible, Background hidden (`webview_service::create_webviews`), the tray popup hidden until the tray icon is clicked (`create_tray_popup`) | Tauri has no multi-webview control in one page on every OS. | **Changed** |
| Bootstrap | `App.OnLaunched`, then the `about:blank` navigation of Background triggers `MainController.LoadWebviews` | `main()`, `determine_initial_mode`, async `create_webviews` | A deterministic start instead of a side effect of a navigation event. | **Improved** |
| Content serving | Virtual hosts mapped to folders; `index-*.html` written to `LocalFolder\Webviews` on disk | `passbolt://` custom protocol, assets embedded with `rust-embed`, index pages generated in memory (`local_folder_service::generate_index_html`) | Portable (no WebView2 API), nothing written to disk that another process could alter between write and load. | **Improved** |
| Origins | `GUID.passbolt.local` during import; `GUID.SERVER-HOST` afterwards, saved as `configuration` and reused at every launch; assets on `rendered.dist` and `background.dist` | `passbolt://UUID.passbolt.localhost`, on Windows `https://passbolt.UUID.passbolt.localhost`; new UUIDs at each launch; assets on the same origin under `/apps/...` | `.localhost` is a secure context in Chromium, required for `crypto.subtle` (isolation); fresh UUIDs per launch are less predictable. Cost: the origin is no longer a subdomain of the server, so cookies must be injected for MFA. | **Trade-off** |
| IPC transport | `chrome.webview.postMessage` and `PostWebMessageAsJson` | Tauri events through the isolation iframe, a pair per webview: `rendered-ipc-*`, `tray-ipc-*`, `background-ipc-*` (`message` towards Rust, `forward` towards the webview) | The only cross-platform channel Tauri offers to page scripts. | **Changed** |
| Sender identification | The `CoreWebView2` that raised `WebMessageReceived`, checked against its own virtual host | The channel name: one global listener per channel (`ipc_listener_service::register_listeners`) | Tauri events carry no sender. The isolation hook lets every webview emit on the six channel names; whether the per-window `core:event:allow-emit` scope stops a webview from using another's channel is not verified, which Windows did not have to ask. | **Regressed** (to confirm) |
| Whitelist | `AllowedTopics.cs` + 34 `Topics/*.cs` classes read by reflection | `models/messaging.rs` `AllowedTopics` + 37 `define_topics!` modules, the tray, quick access, SSO and remember-me ones included | Same lists, built at compile time instead of by reflection. | **Changed** |
| Topics from Rendered | Any listed topic, forwarded to Background | Listed and not reserved (`is_allowed_from_rendered`): 22 topics refused from Rendered and from the tray popup | Rendered is the exposed surface; it must not pass for Rust or Background. | **Improved** |
| Request IDs | One static list for both directions, no expiry | Separate lists for Rendered's and Background's requests, one-shot, 30-minute TTL (`state/ipc_state.rs`) | A response can only answer a request made in the other direction, once. | **Improved** |
| Buffering | `canProceedMessage` buffers and still forwards: messages are delivered twice | Buffer or forward, never both (`buffer_or_forward_to_rendered`) | Bug fix. | **Improved** |
| Storage | Real `localStorage` on disk in both webviews | In-memory `Map` in both webviews, `sessionStorage` for `_passbolt_data`, copy pushed to Rendered over IPC with a 50 ms debounce | Nothing persisted to disk, wiped at quit. Cost: data reloaded at each start and mode change, double memory, a sync to maintain, `storage` events delivered twice. | **Trade-off** |
| Credentials | `PasswordVault`, user name = Windows account name, three entries including `configuration` | `PasswordVault` on Windows (direct WinRT), `keyring` crate on macOS and Linux, user name `com.passbolt.desktop`, two entries | Cross-platform; no `userAccountInformation` capability needed. Entries are not shared with the Windows app. | **Improved** |
| Secrets in memory | `string` fields, no wiping | `Zeroizing` for the cached passphrase and secrets (`state/auth_state.rs`, `state/credential_cache.rs`) | Shorter life of secrets in Rust memory. | **Improved** |
| Rotated private key | Saved as received | Checked by `key_validation::check_rotated_private_key` before saving | A wrong block would lock the user out. | **Improved** |
| HTTP | Every request intercepted by `WebResourceRequested`; XHR to the server proxied by `HttpClient`; other allowed origins reached directly | No network from the webviews (CSP); Background sends `passbolt.http.fetch`, Rust uses `reqwest` (`http_fetch_service`) for the trusted domain and pwnedpasswords only | Tauri cannot intercept requests on every engine. Routing through IPC gives one choke point. Cost: bodies are text only, every call is an IPC round trip. | **Trade-off** |
| Redirects | Never followed (`AllowAutoRedirect = false`) | Followed only on the same origin | Needed by some API flows while keeping the origin lock. | **Changed** |
| Resource filter by context | `IsResourceAllowed`: per webview and per `CoreWebView2WebResourceContext`, media and websocket refused | CSP only | No portable interception API. | **Regressed** |
| Cookies | `CookiesManager`, strict regex on `Set-Cookie`, WebView2 also sees the headers | `CookieState` in Rust, filled and sent only for the trusted origin, never for pwnedpasswords; cleared when the app enters the auth mode; injected into Rendered for MFA (`cookie_service`) | The webviews no longer see the server responses. | **Changed** |
| CSP | Per mode, `meta` tag, `style-src` limited to the theme folder with `style-src-attr 'unsafe-inline'` | Per mode, `meta` tag, `object-src 'none'`, `frame-src` for the isolation iframe only, `style-src 'self' 'unsafe-inline'`; Background `connect-src` limited to IPC and its own origin | Background loses all direct network access; styles are looser. | **Trade-off** |
| Isolation of the bridge | None: any script of the page can `postMessage` | Tauri isolation pattern: a sandboxed iframe whose hook allows only `plugin:event\|emit`, `listen`, `unlisten` and `plugin:opener\|open_url`, with the six event names; capabilities per window | Defence against injected scripts calling native APIs. | **Improved** |
| Native webview hardening | Seven `CoreWebView2.Settings` set to `false` | Windows: the same seven plus zoom, pinch zoom, status bar and general autofill (`webview_security::apply_windows_settings`, with `webview2-com`); macOS: swipe, magnification, link preview, context menu; keyboard and context menu also blocked in JS (`browserSecurityPolyfill.js`); Linux: nothing native yet | Each engine has a different API; Windows and macOS are done. | **Improved** on Windows, **Regressed** on Linux |
| Navigation | Regex allow lists of exact pages and app routes; frame guards written but never subscribed | Own origin only, plus MFA URLs on the trusted origin; `on_new_window` denied | Simpler and origin-based. | **Changed** |
| MFA | TOTP, YubiKey and Duo, including the Duo host and amplitude | TOTP and YubiKey on the trusted origin (`mfa_service::is_mfa_url`); Duo hosts are not allowed | Duo not ported yet. | **Regressed** |
| Session expiry | Navigation to `/auth/login` cancelled, logout replayed | Same (`navigation_service::rendered_navigation_starting`) | Ported as is. | **Changed** (same behaviour) |
| RBAC rewrite | Seven `Deny` actions including `Passkeys.configuration` | Six, without `Passkeys.configuration` (`rbac_service.rs`) | Passkeys came to the Windows app after the fork (extension 5.17+). | **Regressed** (to align) |
| Clipboard | `passbolt.background.clipboard-set-text`, kept out of clipboard history and roaming | `passbolt.clipboard.copy` and `clipboard-set-text` via `arboard`, no history exclusion | `arboard` is portable but does not set the Windows clipboard flags. | **Regressed** on Windows |
| Downloads | UWP `DownloadsFolder` with unique names | `dirs::download_dir()`, sanitized name, `(1)`, `(2)` suffixes | Portable; filenames now sanitized against path traversal. | **Improved** |
| External links | `Launcher.LaunchUriAsync` for three URL prefixes | `tauri-plugin-opener` with the same three, also enforced by the capability scope | Defence in depth. | **Improved** |
| Logging and crashes | `Debug.WriteLine`; a dialog with the stack trace on unhandled exceptions | `log` + `env_logger` with levels; `panic = "abort"` in release, no crash dialog | Leveled logs; the user loses the crash dialog. | **Trade-off** |
| Packaging | MSIX bundle for four CPU architectures, Microsoft Store, sandboxed UWP app | `tauri bundle` with `targets: "all"`; product name and identifier still placeholders (`passbolt-desktops`, `com.passbolt-desktops.app`) | Not finished yet; loses the UWP sandbox and Store updates on Windows unless MSIX is set up. | **Regressed** (for now) |
| Tests | MSTest, 83 C# tests; Jest, 27 test files | Rust, 294 tests; Jest, 31 test files; a GitLab pipeline (`.gitlab-ci.yml`) | More native tests; a few Windows JS tests were not ported (see [JavaScript code reused](webview-code-reuse.md)). | **Improved** |
| Extension version | `passbolt-browser-extension` 5.18 | 5.11.1 | The Windows app kept being aligned with each extension release after the fork. | **Regressed** (to align) |
| System tray | None: one window, closing it ends the app | A tray icon with **Open Passbolt**, **Lock**, **Quit**, close to tray (and minimize to tray on Windows), a quick access popup (`tray_service.rs`) | Brought by passbolt-desktop; on Windows it also keeps the process from being suspended when minimized. | **Improved** |

## Related

- [What improved, what regressed](improvements-and-regressions.md)
- [Security model compared](security-compared.md)
- [Storage, credentials and network compared](storage-credentials-network-compared.md)
- [Architecture of Passbolt Desktop](../architecture/README.md)
