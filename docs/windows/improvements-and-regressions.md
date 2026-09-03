---
title: What improved, what regressed
sidebar_position: 6
---

# What improved, what regressed

Read the verdict of the port in four lists: what Tauri does better than the Windows app, what is a trade-off, what only changed shape, and what the Windows app did that Tauri does not do yet.

Each item says what the Windows app did, what Tauri does, and why. The Tauri side is the code of this branch: [passbolt-desktop](../desktop/README.md) with the fixes of the old `master` on top. The full table is in [Side-by-side comparison](architecture-comparison.md).

## Improved

| Topic | Windows app | Tauri | Why it is better |
|---|---|---|---|
| Platforms | Windows only | macOS, Windows, Linux | One code base for every desktop. |
| Bridge isolation | Any page script can call `chrome.webview.postMessage` | Isolation iframe: only event `emit`, `listen`, `unlisten` and `opener` `open_url` pass, on six event names (`src/isolation/index.js`) | An injected script cannot reach other native commands. |
| Reserved topics | Rendered may send any listed topic, Background receives it as genuine | 22 topics refused from Rendered and from the tray popup (`AllowedTopics::is_allowed_from_rendered`) | Rendered cannot hand Background an account, a passphrase or a session event. |
| Request IDs | One shared list, no expiry | Split by direction, one-shot, 30-minute TTL, tagged with the webview that asked (`WebviewOrigin`) | A response cannot answer a request from the same side, nor answer twice, and goes back only to the webview that asked. |
| Response claim | Any ID of the shared list is forwarded | `claim_response` drops responses nobody waits for; non-UUID unknown topics are dropped | Background cannot invent answers. |
| Message buffering | `canProceedMessage` buffers and forwards: duplicates on replay | Buffer or forward | Fixes double delivery. |
| Background network | Can reach the trusted domain and pwnedpasswords directly (CSP `connect-src`) | `connect-src` limited to IPC and its own origin; every call goes through `passbolt.http.fetch` | The webview holding the private key has no network of its own. |
| Index pages | Written to `LocalFolder\Webviews` on disk, deleted and rewritten at each mode change | Generated in memory per request | No file another process could alter; no disk churn. |
| Assets | Loose files in the install folder, served by virtual host | Embedded in the binary (`rust-embed`), served by `passbolt://` with path checks | Integrity tied to the binary. |
| Secrets in memory | Plain `string` | `Zeroizing` for the cached passphrase and secrets | Wiped on drop. |
| Rotated key | Saved without checks | `key_validation::check_rotated_private_key` against the stored public key | Prevents locking the user out or storing an unencrypted key. |
| Downloads | Raw filename | Sanitized filename, unique suffix | Path traversal blocked. |
| External links | Prefix list in C# | Same list, plus the `opener:allow-open-url` capability scope | Two layers. |
| Credential user name | Windows account name via `userAccountInformation` | Fixed `com.passbolt.desktop` | No extra OS capability; no dependency on the user's profile name. |
| Startup | Starts as a side effect of an `about:blank` navigation event | Explicit `determine_initial_mode` then `create_webviews` | Easier to follow and to test. |
| Native tests | 83 C# tests | 294 Rust tests, run with the JavaScript tests in a GitLab pipeline | Better coverage of routing, validation, state and the HTTP proxy. |
| WebView2 hardening | Seven settings off: devtools, swipe, password autosave, host objects, script dialogs, context menus, accelerator keys | The same seven, plus zoom control, pinch zoom, status bar and general autofill, on the three webviews (`webview_security::apply_windows_settings`) | Same protection, and the browser features a password manager should not expose (autofill) are off too. |
| System tray | None: closing the window ends the app | Tray icon with **Open Passbolt**, **Lock** and **Quit**; close to tray; minimize to tray on Windows; a quick access popup (`tray_service.rs`, `create_tray_popup`) | Quick search and copy without the main window; on Windows the hidden window keeps the process from being suspended, so the session checks and the clipboard clearing keep running. |

## Trade-offs

| Topic | Windows app | Tauri | Better | Worse |
|---|---|---|---|---|
| Storage | Real `localStorage`, on disk, in both webviews | In-memory `Map` in both webviews, `sessionStorage` for `_passbolt_data`, copy pushed to Rendered over IPC with a 50 ms debounce | Nothing persisted on disk, everything wiped at quit; a disk image reveals no cached resource, folder or user lists. | Data refetched at every start and mode change; two copies in memory; a sync protocol to maintain (flush before responses, buffering); each `storage` event reaches React twice. |
| Origins | `GUID.SERVER-HOST`, stable across launches, same site as the server | `UUID.passbolt.localhost`, new at each launch | Unpredictable per run; `.localhost` is a secure context. | The server's cookies no longer apply to the webview: Rust injects them for MFA (`cookie_service::inject_cookies_into_webview`). |
| HTTP | Requests intercepted in the engine, binary bodies streamed | IPC round trip to `reqwest` | One choke point, same on every OS, origin checks in Rust. | Text-only bodies, no size cap, JSON serialization of every response, more latency. |
| CSP | `style-src` limited to the themes folder, inline style attributes only | `style-src 'self' 'unsafe-inline'`, `object-src 'none'`, `frame-src` for isolation | Background network removed. | Inline style elements allowed in all three webviews. |
| Webview engine | One engine, WebView2 | Three engines | Cross-platform. | Three sets of quirks; buffering on page load for WKWebView. |
| Logging | `Debug.WriteLine`, a crash dialog | `log` + `env_logger`, `panic = "abort"` | Leveled, filterable logs. | No crash dialog for the user. |

## Changed (same result)

| Topic | Windows app | Tauri |
|---|---|---|
| Native language | C# on UWP | Rust on Tauri v2 |
| Transport | WebView2 web messages | Tauri events through the isolation iframe, one channel pair per webview |
| Whitelist | Reflection over 34 C# classes | `define_topics!` over 37 Rust modules |
| Envelope | `IPC.cs` with `withMultipleParam` | `IpcMessage` with arguments as a JSON array |
| Navigation guard | Regex list of pages and app routes | Own origin, plus MFA URLs on the trusted origin |
| Redirects | Never followed | Followed on the same origin only |
| Session expiry | `/auth/login` navigation cancelled, logout | Same |
| Ready handshake | `WebviewOrchestratorService` | `NavigationState` ready and page-loaded flags |
| Import answer | `pendingRequestId` answered on `is-ready` | `take_pending_request_by_topic(SAVE_ACCOUNT)` on `is-ready` |
| Failed sign-in | Account removed on `authentication-error` only while Rendered shows the import page and Background the auth page | Account removed only while an import is pending (`account_service::can_rollback_import`); an established account survives a mistyped passphrase |

## Regressed, or not ported yet

| Topic | Windows app | Tauri today | Why | Where to fix |
|---|---|---|---|---|
| Resource filter | Per webview and per resource context; media and websocket refused | CSP only | No portable interception API. | CSP, or a WebView2-specific filter |
| Sender check | WebView2 tells which control posted | Events carry no sender; Rust trusts the channel name, and the isolation hook allows the six names in every webview | Tauri event model. | See [Security](../security/README.md) |
| Web messages off on foreign hosts | `IsWebMessageEnabled` toggled per navigation | Relies on Tauri not granting capabilities to remote pages | Different model; to verify on the MFA pages. | `capabilities/*.json` |
| Duo MFA | Duo hosts, prompt and callback, amplitude | Not allowed | Not ported. | `mfa_service.rs`, `navigation_service.rs` |
| Clipboard history | Excluded from history and roaming | `arboard` default | No flag set on Windows. | `clipboard_service.rs` |
| RBAC | Seven Deny rules | Six, no `Passkeys.configuration` | Added in Windows after the fork. | `rbac_service.rs` |
| Topics of extension 5.12 to 5.18 | 18 topics, passkeys, WebAuthn MFA, site settings | Absent | The Windows app kept aligning. | [IPC and topics compared](ipc-and-topics-compared.md) |
| Desktop controllers | Theme, locale, security token, site settings controllers; session-expired dialog; workspace gate | Absent | Same. | [JavaScript code reused](webview-code-reuse.md) |
| Packaging | MSIX for four architectures, Microsoft Store, UWP sandbox | `tauri bundle`, placeholder name and identifier | Release work not done. | [Roadmap](../roadmap/README.md) |
| Crash dialog | Message and stack trace shown | Process aborts | Not ported. | `main.rs` |

## Related

- [Side-by-side comparison](architecture-comparison.md)
- [Lessons and remaining gaps](lessons-and-gaps.md)
- [Roadmap](../roadmap/README.md)
