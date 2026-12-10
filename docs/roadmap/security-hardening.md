---
title: Security hardening
sidebar_position: 5
---

# Security hardening

Track the security work: what the D0 hardening already fixed, what comes next, and what the Rust
worker adds.

Most items below can ship before the worker. Some disappear with it, and are marked so: fix them
only if the worker is far away.

## Done: the D0 hardening

Merged on `master` with `security/d0-hardening`, then the IPC log fix.

| Area | Fix | Commits |
|---|---|---|
| HTTP proxy | Credential headers are dropped on third-party requests (`api.pwnedpasswords.com`). | `0e1fa7d` |
| HTTP proxy | Cookies set by a third party are ignored. | `f9acff8` |
| HTTP proxy | Only same-origin redirects are followed. | `5e7f6ac` |
| Logs | Cookie values and response bodies stay out of debug logs. | `4c422cc` |
| Logs | IPC message contents stay out of the logs. | `3659cfb` |
| Account | An import is rolled back only while one is pending, and ends once the account signs in. | `98bdd23`, `db3fc04`, `d45f44f` |
| IPC | Rendered may not send the reserved topics. | `ce6bc73`, `e869ea5` |
| IPC | Request IDs expire after thirty minutes; a response nobody waits for is dropped; a response is claimed with its original topic. | `027a66a`, `b4e3206`, `6b8c639` |
| IPC | Answers of Rendered to Background's prompts are tracked and delivered. | `37d68d7`, `d735038` |
| Secrets | The cached passphrase is handed out zeroized. | `8229a5a` |
| Keys | A rotated private key must be the account's key, and the cached key is replaced. | `a61298f`, `67a2617`, `0e326fa`, `9e89010`, `f9e606d` |

## Next: the IPC

| Item | Why | Idea | Status |
|---|---|---|---|
| Authenticate the sender of a message | The listeners registered with `webview.listen()` do not filter the sender in Tauri 2.10.3, so the event name alone tells Rust where a message comes from. See [Security](../security/README.md). | Carry messages through a `#[tauri::command]` that takes a `tauri::Webview` and checks its label; or listen with an explicit target in JavaScript and refuse the other webview's channels per capability. | Proposed |
| Restrict JavaScript listeners | `listen()` registers with target `Any`, and the isolation hook lets both webviews listen on the four channels. | Per-webview allowed channels: Rendered may listen only on `rendered-ipc-forward`. | Proposed |
| Sweep `pending_requests` and `pending_messages` | They have no TTL, unlike `request_ids`. | Expire them on the same schedule. | Proposed |

## Next: the webviews

| Item | Where | Idea | Status |
|---|---|---|---|
| Native hardening on Windows and Linux | `webview_security.rs`: `apply_windows_settings` and `apply_linux_settings` only log, while the previous Windows app applied them all (see [Security compared](../windows/security-compared.md)) | Apply the WebView2 settings listed in the module (password autosave, host objects, script dialogs, context menus, accelerator keys, swipe) and their WebKitGTK equivalents. | Proposed |
| Fail closed | `webview_service::create_webviews` shows the webview even if `harden()` fails | Do not show the window. | Proposed |
| Narrow the opener | `capabilities/rendered-webview.json` grants `opener:default` next to the scoped `opener:allow-open-url` | Drop `opener:default`. | Proposed |
| Drop `style-src 'unsafe-inline'` | Both CSPs, `local_folder_service.rs` | Hashes or nonces for the styles the bundles inject. | Proposed |
| Exact host match | `ProtocolService::handle_request` uses `host.starts_with(uuid)` | Compare with `UUID.passbolt.localhost` exactly. | Proposed |
| Parse external links | `navigation_service::handle_new_window_requested` matches a prefix of the raw string | Parse the URL and compare scheme and host, as `is_trusted_origin` does. | Proposed |
| Embed only what is served | `RenderedSrcAssets` embeds all of `apps/rendered-webview/src`, tests included | Embed only `Stylesheet.js`. | Proposed |
| Remove the `test` feature | The `tauri` dependency enables `test` in normal builds | Move it to `[dev-dependencies]`. | Proposed |

## Next: secrets in memory and logs

| Item | Where | Idea | Status |
|---|---|---|---|
| Zeroize every copy of the passphrase and the account kit | `serde_json::Value` copies in `auth_service.rs` and `background_handlers.rs` | Serialize from the `Zeroizing` value, or wipe the built strings. Disappears with the worker. | Proposed |
| Redacted `Debug` | `AccountSecret` and `MfaRequest` derive `Debug` | Implement `Debug` by hand. | Proposed |
| Clear the credential cache on logout | `auth_service::logout` | Clear `CredentialCache` if the auth screen can read the keyring again. | Proposed |
| No raw payload on a parse error | `ipc_listener_service` logs the full payload at `error!`, even in release builds | Log the length. | Proposed |
| No profiling output in release | `[MFA_PERF]` lines go to stderr in every build | Gate them behind `debug_assertions` or `log`. | Proposed |

## Next: network and native side effects

| Item | Where | Idea | Status |
|---|---|---|---|
| Pin the server | `build_http_client` trusts the system store only | Optional pinning of the server certificate or key recorded at import. | Proposed |
| A real cookie jar | `CookieState` keeps `name=value` only | Honour path, expiry and `Secure`, for example with reqwest's `cookie_store`. | Proposed |
| Bound response bodies | `handle_fetch` reads the body fully | Cap the size. | Proposed |
| Keep copies out of the clipboard history | `clipboard_service.rs` calls `set_text`; the Windows app set `IsAllowedInHistory = false` and `IsRoamable = false` | Use `arboard`'s `SetExtWindows::exclude_from_history` on Windows, as the previous app did. | Proposed |
| Clear the clipboard | `clipboard_service.rs` | Clear it after a delay if it still holds the secret. | Proposed |
| Bound downloads | `download_service.rs` has no size limit and overwrites after 99 name clashes | Cap the size; fail instead of overwriting. | Proposed |
| Update the pinned server key | No topic writes `server_public_armored_key` after a server key replacement | A native topic with validation. | Proposed |

## With the Rust worker

These come with the [migration](migration-phases.md), mostly in phase 7.

| Item | Status |
|---|---|
| The worker in an OS sandbox: `deny default` on macOS, an AppContainer and a Job object on Windows. | Planned |
| The key's memory locked (`mlock`, `VirtualLock`) and zeroized; the worker forgets the key and the passphrase at logout, after inactivity, and when the OS session locks or sleeps. | Planned |
| A watchdog: if the worker dies, the UI goes back to the auth mode. | Planned |
| Frames with a maximum size, `deny_unknown_fields` and a timeout; keyring writes with a validated schema. | Planned |
| Checks of the browser extension ported one by one: entity validation, server key change detection, metadata key pinning, signature checks. A checklist per controller. | Planned |
| Negative tests for rPGP: a tampered message, a wrong signer, an expired or revoked key must fail as they do with OpenPGP.js. | Planned |
| The worker launched from an absolute path in the bundle, its signature checked, never from `PATH`. | Planned |

## Supply chain

| Item | Status |
|---|---|
| `cargo deny` and `cargo audit` in CI. | Proposed |
| Decide on RUSTSEC-2023-0071 (Marvin attack on the `rsa` crate, a timing side channel in RSA decryption), which rPGP depends on. | Planned |
| `npm audit` and `lockfile-lint` in CI for both webviews; fix the stale `--allowed-urls` value of the Background. | Proposed |

## What does not change

- The passphrase is typed in Rendered and crosses the broker: a script injected in Rendered can
  read it, today and with the worker. The broker must stop caching it.
- Decrypted secrets cross the broker to be shown.
- MFA loads the server's page in Rendered with the session cookie. A test should prove that a
  remote origin has no IPC access.

## Related

- [Security](../security/README.md)
- [Rust worker](rust-worker.md)
- [Migration phases](migration-phases.md)
