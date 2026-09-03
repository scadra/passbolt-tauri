---
title: Storage, credentials and network compared
sidebar_position: 9
---

# Storage, credentials and network compared

Compare where the Windows app and Passbolt Desktop keep data and secrets, and how they reach the Passbolt server, with the reason and the verdict for each change.

## Webview storage

The browser extension code calls `chrome.storage.local` all the time: resources, folders, users, settings, and `_passbolt_data` (the account configuration). Both apps polyfill it in Background and copy the writes to Rendered.

| | Previous Windows app | Tauri |
|---|---|---|
| Background store | `localStorage` (`storagePolyfill.js` maps `get`, `set`, `remove`, `clear` to it) | Module-level `Map` (`memoryStore`), plus `sessionStorage` for `_passbolt_data` |
| Persistence | On disk, in the WebView2 profile of the app, across launches | Memory only; `sessionStorage` lives as long as the webview and its origin, and the origin changes at each launch |
| Sync to Rendered | One `passbolt.background.localstorage-update` per write, posted at once | Writes batched for 50 ms, flushed before any response (`IPCHandler.emit`), buffered by Rust until Rendered is ready; also sent to the tray popup, with its own buffer |
| Rendered store | `localStorage`, written by `RenderedWebview.js` | `renderedStore` `Map` written by `IPCHandler._handleEarlyStorageSync`, plus `sessionStorage` for `_passbolt_data` |
| React reads | `WebviewStorage.js` from `localStorage` | `WebviewStorage.js` from `renderedStore`, then `sessionStorage` |
| Wipe | `Profile.ClearBrowsingDataAsync()` when the import app starts | Nothing to wipe: the process exit clears it |

```mermaid
flowchart LR
  subgraph Win["Windows app"]
    WB["Background localStorage on disk"] -- "postMessage per write" --> WC["C# BackgroundTopic"] --> WR["Rendered localStorage on disk"]
  end
  subgraph Tau["Tauri"]
    TB["Background Map + sessionStorage"] -- "50 ms batch, IPC" --> TR["Rust buffer_or_forward"] --> TRV["Rendered Map + sessionStorage"]
  end
```

**Verdict: Trade-off.**

- Better for security: the cached lists of resources, folders, users and the account configuration never reach the disk. A stolen or imaged disk reveals nothing from the webviews, and a quit wipes everything. The Windows app left that data in the WebView2 profile until the next import.
- Worse for the rest:
  - Every start and every mode change reloads the data from the server.
  - The data lives three times in memory: in Background, in Rendered and in the tray popup.
  - The sync needs a debounce, a flush before responses, and Rust buffering per webview; `_passbolt_data` survives the navigation only through `sessionStorage` (see [Reverted in favour of desktop](../desktop/reverted-in-favour-of-desktop.md)).
  - Each `storage` event reaches the React contexts twice (once from the early sync, once from `RenderedWebview`).
- Why: persisting the extension's caches made sense in a browser profile; in a desktop app that re-authenticates at each launch, memory is enough, and the sync had to be rewritten anyway because Tauri events are asynchronous and WKWebView cannot receive messages while loading.

Details: [Webviews](../webviews/README.md).

## Account credentials

| | Previous Windows app | Tauri |
|---|---|---|
| API | `Windows.Security.Credentials.PasswordVault` from C# | `PasswordVault` from Rust (`windows` crate, `Security_Credentials`) on Windows; `keyring` crate (Keychain, Secret Service) on macOS and Linux (`services/keyring_service.rs`) |
| Resource names | `account-metadata`, `account-secret`, `configuration` | `account-metadata`, `account-secret` |
| User name | The Windows account name (`LocalUserManager`) | `com.passbolt.desktop` |
| JSON format | `AccountMetaData`, `AccountSecret` with the same `snake_case` names | `models/account_metadata.rs`, `models/account_secret.rs`, same names |
| Overwrite | `vault.Add` | Delete then `Add` (`PasswordVault` does not overwrite) |
| Read at start | On every message in `BackgroundTopic` (reads `account-metadata` each time) | Once at start, cached in `CredentialCache` |
| Debug builds | Same store | Same store |

**Verdict: Improved.**

- Why `PasswordVault` again on Windows: the Win32 `CredWrite` used by the `keyring` crate caps the secret at 2560 bytes, too small for an armored private key; `PasswordVault` has no such limit (comment in `keyring_service.rs`).
- Why a fixed user name: no `userAccountInformation` capability, and no dependency on a profile name that can change.
- Cost: the entries are not those of the Windows app (different user name and package), so a user moving from the Windows app imports the account kit again.
- Caching avoids repeated keyring prompts on macOS; the security pages note that the cache is not cleared at logout.

## HTTP

| | Previous Windows app | Tauri |
|---|---|---|
| Who sends | WebView2 sends; C# intercepts every request with `WebResourceRequested` | Background calls `fetch`, `fetchPolyfill.js` sends `passbolt.http.fetch`; Rust sends with `reqwest` (`services/http_fetch_service.rs`) |
| Trusted domain | Proxied by `HttpClient` | Proxied by `reqwest` |
| pwnedpasswords | Reached directly by the webview | Proxied, without credentials headers or cookies |
| Locales | Fetched from `rendered.dist` and `background.dist` | Served by `passbolt.rendered.asset-fetch` (Rendered) and the `passbolt://` protocol |
| Other origins | Duo and amplitude during MFA; everything else refused with `403` | Refused with `403 Unauthorized domain` |
| `OPTIONS` | Answered locally, `200` + CORS headers | Answered locally (`FetchResponse::preflight()`) |
| Redirects | Never followed | Followed on the same origin only |
| Bodies | Streams, binary safe | Text |
| Errors | `400` with `header.message` and `body` | `502` with `Request failed: ...` |
| TLS | System trust store | System trust store |

**Verdict: Trade-off.** One choke point in Rust, identical on every OS, with origin checks done on parsed URLs. In exchange, every request is an IPC round trip with JSON-encoded bodies, binary responses are not supported, and nothing caps the body size.

Why: Tauri has no cross-platform equivalent of `WebResourceRequested`. Intercepting with a custom protocol would not work for `https://` requests, so the app removed the network from the webviews instead.

## Cookies

| | Previous Windows app | Tauri |
|---|---|---|
| Store | `CookiesManager`: `Dictionary<string, string>` | `CookieState` (`state/cookie_state.rs`) |
| Parsing | Strict regex over the whole `Set-Cookie` line, then `name=value` | `name=value` before the first `;` |
| Origins | Captured from trusted-domain responses | Captured from trusted-domain responses only; pwnedpasswords cookies ignored |
| Sent | By WebView2 itself, which also saw the `Set-Cookie` headers | By Rust, as one `Cookie` header, to the trusted origin only |
| Read by JS | `passbolt.background.get-cookie` | Same topic |
| MFA | The server page in Rendered had its cookies from WebView2 | Rust injects the jar into Rendered before navigating (`cookie_service::inject_cookies_into_webview`) |
| Logout | Not cleared | `CookieState::clear()` each time the app enters the auth mode (`navigation_service::navigate_both_webviews`): logout, the tray's **Lock**, session expiry |

**Verdict: Changed.** The cookies now live where the requests are made. Clearing at logout is better; dropping the attributes (path, expiry, `Secure`) is a simplification the security pages list.

## Clipboard and downloads

| | Previous Windows app | Tauri | Verdict |
|---|---|---|---|
| Clipboard | `Clipboard.SetContentWithOptions`, `IsAllowedInHistory = false`, `IsRoamable = false` | `arboard::Clipboard::set_text` | **Regressed** on Windows: copied secrets can appear in Windows clipboard history (Win+V) and cloud clipboard. `arboard` 3 has a Windows option for this (`SetExtWindows::exclude_from_history`) that the app does not call. |
| Downloads | UWP `DownloadsFolder.CreateFileAsync`, `GenerateUniqueName` | `dirs::download_dir()`, `sanitize_filename`, `unique_path` | **Improved**: portable and path-traversal safe. |

## Related

- [Windows app network, storage and security](windows-app-network-and-security.md)
- [Security model compared](security-compared.md)
- [Services of Passbolt Desktop](../services/README.md)
