---
title: Migration phases
sidebar_position: 3
---

# Migration phases

Follow the move from the Background webview to the Rust worker, phase by phase, with a way back
for each topic until the end.

The migration never stops the app. A routing table sends each topic either to the webview or to
the worker, so topics move one by one and can move back. Both backends share the session, because
the cookie jar and the CSRF token already live in the Tauri process.

## Three webviews today, two at the end

The app has three webviews: Rendered (the main window), the tray popup (`tray-popup`, the quick
access) and Background. Only Background is replaced. Rendered and the tray popup are both clients
of the backend: they keep their channels, their topics and the restrictions of
`RenderedTopicService`, and Rust keeps sending each response to the webview that asked
(`WebviewOrigin`).

```mermaid
flowchart LR
  subgraph Today["Today"]
    R1["Rendered"] -- "rendered-ipc-*" --> Rust1["Rust broker"]
    T1["Tray popup"] -- "tray-ipc-*" --> Rust1
    Rust1 -- "background-ipc-*" --> B1["Background webview"]
  end
  subgraph End["After phase 6"]
    R2["Rendered"] -- "rendered-ipc-*" --> Rust2["Rust broker"]
    T2["Tray popup"] -- "tray-ipc-*" --> Rust2
    Rust2 -- "pipes" --> W2["Rust worker"]
  end
```

What this means for each phase:

- The worker answers requests from both clients; the broker routes its responses with the
  `WebviewOrigin` stored by `IpcState::add_request_id`, as it does today.
- Storage updates go to both clients, each with its own buffer (`pending_messages` and
  `pending_messages_tray`).
- The topics only the tray popup uses move with the others: `passbolt.auth.check-status`,
  `passbolt.auth.is-mfa-required`, `passbolt.auth.logout` in auth mode,
  `passbolt.remember-me.get-user-latest-choice`, and the two stubs
  `passbolt.sso.get-local-configured-provider` and `passbolt.quickaccess.prepare-resource`.
- Topics Rust answers itself for the tray (`passbolt.tray.*`, `passbolt.tabs.*`,
  `passbolt.active-tab.close`, `passbolt.quickaccess.update-window-height`) do not move.

| Phase | Goal | Status |
|---|---|---|
| [0. Spikes](#phase-0-spikes) | Prove rPGP, the broker and the sandbox before committing. | In progress |
| [1. Foundations](#phase-1-foundations) | Workspace, `BackgroundBackend`, worker launch, IPC recorder. No functional change. | In progress |
| [2. Import and auth](#phase-2-import-and-auth) | The first two modes on the worker, with the tray popup's sign-in. | Planned |
| [3. Workspace, read](#phase-3-workspace-read) | Lists, details, secrets, permissions, RBAC, for the workspace and the quick access. | Planned |
| [4. Workspace, write](#phase-4-workspace-write) | Create, edit, share, move, groups. | Planned |
| [5. Account and admin](#phase-5-account-and-admin) | Users, keys, MFA settings, policies, import and export. | Planned |
| [6. Switch over](#phase-6-switch-over) | Every topic on the worker, then remove the Background webview. Rendered and the tray popup stay. | Planned |
| [7. Worker sandbox](#phase-7-worker-sandbox) | OS sandbox, memory locking, watchdog. In parallel from phase 1. | Planned |

## Phase 0: spikes

Each spike must pass, or the plan is revised, starting with the choice of engine.

| Spike | Question | Status |
|---|---|---|
| rPGP interop | Do real keys (RSA 3072 and 4096, ECC) and messages from OpenPGP.js 6, gopenpgp and GnuPG decrypt and verify? rPGP is built without bzip2: check that no Passbolt client emits it. | Planned |
| Performance (D1-2) | How fast does rPGP decrypt the v5 metadata of a large vault? | **Done** on `feat/rust-worker`: 0.10 s to 1.34 s for 4,355 resources on 10 threads. |
| Login through the broker | Does `PassboltSdk::login` work with an `HttpClient` that goes through `http_fetch_service.rs` and its cookie jar? | Planned |
| Worker and sandbox | Can a child process with pipes run under `deny default` on macOS and an AppContainer without capabilities on Windows, and fail to open a file or a socket? | Planned |

## Phase 1: foundations

- A Cargo workspace in `src-tauri/`, Rust 1.88 (required by `pgp` 0.21). **Done** on
  `feat/rust-worker`, with the `passbolt-core` crate.
- `opt-level = 3` for `pgp`, `rsa`, `num-bigint-dig`, `sha2` and `aes` in the dev profile, or RSA
  is unusable in debug builds.
- A `BackgroundBackend` trait in the broker, with `WebviewBackend` (today) and `WorkerBackend`
  (pipes). Both receive requests from Rendered and from the tray popup; the response is routed by
  `IpcState::claim_response`, whatever the backend.
- The routing table per topic.
- The worker launched with `std::process::Command` from a binary bundled with
  `bundle.externalBin`: absolute path, empty environment, the two pipes as the only inherited
  handles. No `shell` permission granted to any webview.
- An IPC recorder in debug builds that writes each request and response as a reference fixture per
  topic, on test accounts only.

## Phase 2: import and auth

- SDK: an unauthenticated client, `lock()`, a public authenticated request method (see
  [passbolt-sdk work](passbolt-sdk.md)).
- Controllers: `AuthImportEvents` (check the account kit, check the passphrase, import),
  `AuthEvents` (sign in; server key: verify, read, replace; check status, is MFA required, logout
  for the tray popup), `DesktopEvents` (logout, `rendered.is-ready`), `AccountEvents`,
  `RememberMeEvents`, `ConfigEvents`, `LocaleEvents`, `OrganizationSettingsEvents`, and the SSO
  stub.
- Server key verification keeps the account-not-found report of `DesktopServerKeyVerifier`.
- The flow of `DesktopAuthenticateController`: check the passphrase, read the organization
  settings, sign in, then `auth.redirect-to-mfa` or `auth.after-login`. Neither message carries
  the passphrase any more.
- Worker services: a `PassphraseStore` (`SecretString` with expiry), the session check and
  keep-alive that replace `alarmPolyfill` and `authSessionCheckService`, and
  `auth.after-logout`.
- Keep the current guard: `background.authentication-error` rolls back an import only while one is
  pending.
- The tray's **Lock** (`auth_service::logout`) tells the worker to forget the passphrase and the
  key, instead of relying on a page reload.

## Phase 3: workspace, read

- A `LocalStorageMirror` that fills the keys the styleguide reads (`_passbolt_data`, `resources`,
  `folders`, `users`, `groups-<id>`, `resourceTypes`, `roles`, metadata settings) through
  `localstorage-update`, still flushed before the response, and sent to both Rendered and the tray
  popup. With no Background page reload, `_passbolt_data` no longer needs its `sessionStorage`
  copy on the backend side.
- The quick access: `passbolt.quickaccess.prepare-resource` (today an empty stub), search and copy
  from the tray popup.
- Controllers: local storage updates, resource types, `find-details`, secrets by resource,
  permissions, comments, action logs, tags, favorites, `rbacs.find-me` with the desktop denies of
  `rbac_service.rs`, metadata settings, session keys, metadata key trust confirmation.
- The DTOs must match the styleguide's entities exactly. This is the largest regression risk,
  covered by the fixtures of phase 1.

## Phase 4: workspace, write

- Resources (create, edit, delete, move, expiry, grid settings), folders (with the move strategy
  prompt), sharing (simulation, resources, folders, ARO search), groups (update with re-encryption
  and dry run), progress events.
- SDK: batch decryption without the `native` feature, crypto off the executor thread, zeroized
  outputs.

## Phase 5: account and admin

- Users (CRUD, avatar, security token, resend invitation), keys (info, download, passphrase
  rotation), theme, locale, MFA settings, password and passphrase policies, expiry, secret history,
  account recovery, CSV then KDBX import and export, pwned passwords.
- SDK: the missing endpoints and KDBX in a shared crate.

## Phase 6: switch over

- Every topic routed to the worker. One release keeps the webview behind a flag, then it goes.
- Removed: `apps/background-webview/`, `WebviewBackend`, `capabilities/background-webview.json`,
  the Background window in `webview_service.rs`, its embedded `dist` in `protocol_service.rs`, its
  CSP in `local_folder_service.rs`, its WebView2 hardening call, `cookie_service::get_cookie`,
  `AuthState`, `send_account_kit`, the `background-ipc-message` listener and the two Background
  channels in `src/isolation/index.js`.
- Kept: Rendered and the tray popup, their capabilities, their four channels and their listeners
  in `ipc_listener_service.rs`, `RenderedTopicService`, `tray_service.rs`, `tray_handlers.rs`, and
  the reload of the popup on a mode change.
- `CLAUDE.md` updated: it is already wrong on several points (two webviews instead of three, the
  `.passbolt.local` suffix, 16 native topics instead of 21, the debug credential files).

## Phase 7: worker sandbox

Starts with phase 1 and runs in parallel. Targets macOS and Windows; Linux comes later.

| Platform | Measures |
|---|---|
| macOS | A `deny default` sandbox profile for the worker binary, hardened runtime, `PT_DENY_ATTACH`. |
| Windows | An AppContainer without capabilities, a Job object (no child process, killed with its parent), mitigation policies, only the two pipes inherited. |

On every platform: the key's memory locked (`mlock`, `VirtualLock`) and zeroized, and a watchdog
in the broker that sends Rendered and the tray popup back to the auth mode if the worker dies.

The broker treats the worker as untrusted for anything privileged: HTTP to the trusted domain only,
binary bodies in base64, sanitized download names in a fixed folder, a bounded clipboard, a
validated schema for keyring writes, and frames with a maximum size, `deny_unknown_fields` and a
timeout per request.

## How it is verified

- **Contract tests**: for each topic, replay the recorded fixtures against the Rust controller with
  a mocked API (`wiremock`) and compare the JSON.
- **Shadow mode** for read-only topics: the router sends the request to both backends and logs the
  differences, in debug builds. It compares structures or hashes, never values.
- **Existing tests** stay green; the passphrase relay tests are rewritten in phase 2.
- **Sandbox tests** per OS: a test binary tries to open a file, a socket and to start a process;
  all three must fail.
- **Fuzzing** with `cargo fuzz`: the frame decoder and the request of each controller.
- **End to end** against a local Passbolt Pro API: import, sign in with and without MFA, list,
  decrypt, create, share, update a group, export, log out, on a v4 and a v5 account; then the
  same from the tray popup: sign in, search, copy, create, **Lock**.

## Related

- [Rust worker](rust-worker.md)
- [Desktop integration](desktop-integration.md): the tray and its popup
- [passbolt-sdk work](passbolt-sdk.md)
- [Security hardening](security-hardening.md)
