---
title: Security hardening
sidebar_position: 5
---

# Security hardening

Track the security work: what this branch already does, what comes next, and what the Rust worker
adds.

Most items below can ship before the worker. Some disappear with it, and are marked so: fix them
only if the worker is far away.

## Done

This branch carries the code of passbolt-desktop, which brought the WebView2 hardening, and the
D0 hardening of the old `master`, kept on top. [Fixes kept on top](../desktop/fixes-kept-on-top.md)
gives the detail of each fix and what it changes.

### From passbolt-desktop

| Area | What | Where |
|---|---|---|
| Webviews | WebView2 settings turned off on Windows: context menus, script dialogs, zoom control, status bar, host objects, devtools, accelerator keys, general autofill, password autosave, pinch zoom, swipe navigation. Applied to all three webviews. | `src-tauri/src/services/webview_security.rs` `apply_windows_settings` |
| IPC | One listener per channel, registered once: the channel name tells Rust which webview sent a message, and a handler no longer runs once per window. | `src-tauri/src/services/ipc_listener_service.rs` |
| IPC | The tray popup has its own channels, `tray-ipc-message` and `tray-ipc-forward`, and Background's responses go back to the webview that asked (`WebviewOrigin`). | `ipc_listener_service.rs`, `src-tauri/src/state/ipc_state.rs` |
| Session | The cookie jar is cleared when the app enters the auth mode. | `navigation_service::navigate_both_webviews` |
| State | Poison-free locks: a panic while a lock is held no longer breaks every later access. | `src-tauri/src/utils/sync.rs` |
| Secrets | The credential cache lives under one lock, so `clear` is atomic; `AccountSecret` is zeroized on drop. | `src-tauri/src/state/credential_cache.rs` |

### Kept from the old master

| Area | Fix | Commits on master |
|---|---|---|
| HTTP proxy | Requests are classified as going to the Passbolt server or to `api.pwnedpasswords.com` (`classify_origin`); session cookies go to the server only. | `60d004a`, `65bbbb5` |
| HTTP proxy | Credential headers are dropped on third-party requests. | `0e1fa7d` |
| HTTP proxy | Cookies set by a third party are ignored. | `f9acff8` |
| HTTP proxy | Only same-origin redirects are followed. | `5e7f6ac` |
| Logs | Cookie values and response bodies stay out of debug logs. | `4c422cc` |
| Logs | IPC message contents stay out of the JavaScript logs; on this branch, tray payloads stay out of the Rust logs too. | `3659cfb` |
| Account | An import is rolled back only while one is pending (`import_pending`), and ends once the account signs in: a failed sign-in no longer wipes the account. | `98bdd23`, `db3fc04`, `d45f44f` |
| IPC | Rendered and the tray popup may not send the 22 reserved topics. | `ce6bc73`, `e869ea5` |
| IPC | Request IDs expire after thirty minutes; a response nobody waits for is dropped; a response is claimed with its original topic and its origin. | `027a66a`, `b4e3206`, `6b8c639` |
| IPC | Answers to Background's prompts are tracked and delivered once; only Rendered may answer. | `37d68d7`, `d735038` |
| Secrets | The cached passphrase is handed out zeroized. | `8229a5a` |
| Keys | A rotated private key must be the account's key and keep a passphrase (`key_validation.rs`), and the cached key is replaced. | `a61298f`, `67a2617`, `0e326fa`, `9e89010`, `f9e606d` |
| Auth | An account the server no longer knows is reported (`DesktopServerKeyVerifier`) instead of crashing on a missing browser tab. | `1ca92e6` |

Five fixes of `master` were reverted because passbolt-desktop solves the same problem in another
way: see [Reverted in favour of desktop](../desktop/reverted-in-favour-of-desktop.md).

## Next: the IPC

| Item | Why | Idea | Status |
|---|---|---|---|
| Authenticate the sender of a message | Rust trusts the channel name. The isolation hook lets every webview emit and listen on all six channel names (`src/isolation/index.js`), and each capability allows `core:event:allow-emit` scoped to its own window. Whether that scope stops a webview from emitting on another webview's channel in Tauri 2.10.3 is not verified. See [Security](../security/README.md). | Carry messages through a `#[tauri::command]` that takes a `tauri::Webview` and checks its label; or give each webview's isolation hook only its own two channels. | Proposed |
| Restrict JavaScript listeners | `listen()` registers with target `Any`, and the hook lets the three webviews listen on the six channels. | Per-webview allowed channels: Rendered on `rendered-ipc-forward`, the tray on `tray-ipc-forward`, Background on `background-ipc-forward`. | Proposed |
| Sweep `pending_messages` | `pending_requests` now expires with its request ID, but both message buffers have no TTL; they are cleared only by `reset_for_navigation`. | Cap or expire them. | Proposed |
| Wire or remove the unused tray topics | `passbolt.tray.show-popup` and `passbolt.tray.lock-session` are whitelisted, so the tray and Rendered may send them, but no code handles them: they reach Background as unknown topics. | Remove them from `TrayTopics`, or handle them in Rust. | Proposed |

## Next: the webviews

| Item | Where | Idea | Status |
|---|---|---|---|
| Native hardening on Windows | `webview_security.rs` `apply_windows_settings` | Brought by passbolt-desktop. Left: `IsWebMessageEnabled`, which the Windows app toggled per navigation, has no equivalent. | Done |
| Native hardening on Linux | `apply_linux_settings` only logs | The WebKitGTK equivalents: context menu, developer extras, back-forward gestures. | Proposed |
| Check each WebView2 setting | Every setter result is discarded (`let _ =`); a missing interface is logged at `debug` only | Log a failed setter at `warn`, so a runtime that ignores a setting shows. | Proposed |
| Fail closed | `create_rendered_webview` and `create_tray_popup` show the window even if `harden()` fails | Do not show the window. | Proposed |
| Guard the tray popup's navigation | `create_tray_popup` sets no `on_navigation` nor `on_new_window`, unlike Rendered and Background | Allow its own origin only, and deny new windows. | Proposed |
| Narrow the opener | `capabilities/rendered-webview.json` and `capabilities/tray-popup.json` grant `opener:default` next to the scoped `opener:allow-open-url` | Drop `opener:default` from both. | Proposed |
| Drop `style-src 'unsafe-inline'` | Rendered, tray and Background CSPs, `local_folder_service.rs` | Hashes or nonces for the styles the bundles inject. | Proposed |
| Exact host match | `ProtocolService::handle_request` and the asset path use `host.starts_with(uuid)` for the three UUIDs | Compare with `UUID.passbolt.localhost` exactly. | Proposed |
| Parse external links | `navigation_service::handle_new_window_requested` matches a prefix of the raw string | Parse the URL and compare scheme and host, as `is_trusted_origin` does. | Proposed |
| Embed only what is served | `RenderedSrcAssets` embeds all of `apps/rendered-webview/src`, tests included | Embed only `Stylesheet.js`. | Proposed |
| Remove the `test` feature | The `tauri` dependency enables `test` in normal builds; `devtools` too | Move `test` to `[dev-dependencies]`; enable `devtools` in debug builds only. | Proposed |

## Next: secrets in memory and logs

| Item | Where | Idea | Status |
|---|---|---|---|
| Zeroize every copy of the passphrase and the account kit | `String::clone(&passphrase)` in `auth_service::deliver_cached_passphrase`, the `serde_json::json!` account kit in `send_account_kit` | Serialize from the `Zeroizing` value, or wipe the built strings. Disappears with the worker. | Proposed |
| Redacted `Debug` | `AccountSecret` and `MfaRequest` derive `Debug` | Implement `Debug` by hand. | Proposed |
| Clear the credential cache on lock | `auth_service::logout`, called by the tray's **Lock** too, keeps `CredentialCache` | Clear it if the auth screen can read the keyring again. | Proposed |
| No raw payload on a parse error | The three listeners of `ipc_listener_service` log the full payload at `error!`, even in release builds | Log the length. | Proposed |
| No profiling output in release | `[MFA_PERF]` lines go to stderr in every build (`auth_service.rs`, `background_handlers.rs`) | Remove them or route them through `debug_service::trace_debug`. | Proposed |
| Silence the JavaScript logs in release | `Logger` is silent only when `NODE_ENV` is `production`, but both `webpack.config.js` build in `development` mode; about twenty `console.log` calls remain (`main-workspace.js`, `clipboardEvents.js`, `AppAuthentication.js`, the polyfills), against the `use-logger-not-console` rule | Production bundles for release, and `Logger` everywhere. | Proposed |

## Next: network and native side effects

| Item | Where | Idea | Status |
|---|---|---|---|
| Pin the server | `build_http_client` trusts the system store only | Optional pinning of the server certificate or key recorded at import. | Proposed |
| A real cookie jar | `CookieState` keeps `name=value` only | Honour path, expiry and `Secure`, for example with reqwest's `cookie_store`. | Proposed |
| Bound response bodies | `handle_fetch` reads the body fully (`response.text()`) | Cap the size. | Proposed |
| Keep copies out of the clipboard history | `clipboard_service::write_to_clipboard` calls `set_text`; the Windows app set `IsAllowedInHistory = false` and `IsRoamable = false` | Use `arboard`'s `SetExtWindows::exclude_from_history` on Windows, as the previous app did. | Proposed |
| Clear the clipboard | `clipboard_service.rs` | Clear it from Rust after a delay if it still holds the secret. Today a Background alarm does it, and it stops if the OS suspends the process, which the tray avoids on Windows only. | Proposed |
| Bound downloads | `download_service.rs` has no size limit, and `unique_path` gives up after 99 name clashes | Cap the size; fail instead of overwriting. | Proposed |
| Update the pinned server key | No topic writes `server_public_armored_key` after a server key replacement | A native topic with validation. | Proposed |

## With the Rust worker

These come with the [migration](migration-phases.md), mostly in phase 7.

| Item | Status |
|---|---|
| The worker in an OS sandbox: `deny default` on macOS, an AppContainer and a Job object on Windows. | Planned |
| The key's memory locked (`mlock`, `VirtualLock`) and zeroized; the worker forgets the key and the passphrase at logout, at the tray's **Lock**, after inactivity, and when the OS session locks or sleeps. | Planned |
| A watchdog: if the worker dies, the UI and the tray popup go back to the auth mode. | Planned |
| Frames with a maximum size, `deny_unknown_fields` and a timeout; keyring writes with a validated schema. | Planned |
| Checks of the browser extension ported one by one: entity validation, server key change detection, metadata key pinning, signature checks. A checklist per controller. | Planned |
| Negative tests for rPGP: a tampered message, a wrong signer, an expired or revoked key must fail as they do with OpenPGP.js. | Planned |
| The worker launched from an absolute path in the bundle, its signature checked, never from `PATH`. | Planned |

## Supply chain

| Item | Status |
|---|---|
| `cargo audit` and `npm audit --audit-level=critical` run in the GitLab pipeline (`audit:rust`, `audit:js`), but with `allow_failure: true`. Make them blocking. | In progress |
| `cargo deny` (licences, sources, duplicates). | Proposed |
| Decide on RUSTSEC-2023-0071 (Marvin attack on the `rsa` crate, a timing side channel in RSA decryption), which rPGP depends on. | Planned |
| `lockfile-lint` runs in `npm run lint` of both webviews, in CI and in the pre-push hook; fix the stale `--allowed-urls` value of the Background. | In progress |
| Secret detection: `gitleaks` runs in CI (`secret-detection`), not blocking. | In progress |

## What does not change

- The passphrase is typed in Rendered, or in the tray popup, and crosses the broker: a script
  injected in either can read it, today and with the worker. The broker must stop caching it.
- Decrypted secrets cross the broker to be shown, in Rendered and in the tray popup.
- MFA loads the server's page in Rendered with the session cookie. A test should prove that a
  remote origin has no IPC access.

## Related

- [Security](../security/README.md)
- [Fixes kept on top](../desktop/fixes-kept-on-top.md)
- [Rust worker](rust-worker.md)
- [Migration phases](migration-phases.md)
