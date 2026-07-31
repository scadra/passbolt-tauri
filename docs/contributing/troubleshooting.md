---
title: Troubleshooting
sidebar_position: 6
---

# Troubleshooting

Find the cause of a build, startup, keyring, IPC or test problem from the message you see.

Start with more logs: run `npm run tauri:dev:debug` and open the DevTools console of the webview
involved (debug builds open both). Most problems leave a line in one of the two.

## Build and install

### `folder '.../apps/rendered-webview/dist' does not exist`

The `#[derive(RustEmbed)]` structs of `src-tauri/src/services/protocol_service.rs` embed
`apps/rendered-webview/dist`, `src`, `img` and `apps/background-webview/dist`, and refuse to
compile when a folder is missing. Build the webviews first:

```bash
npm run build:all
```

This applies to `cargo build`, `cargo test`, `cargo clippy` and `tauri dev` alike.

### `npm install` fails on `secrets-passbolt`

`passbolt-browser-extension` depends on `github:passbolt/secrets.js#v2.0.1`, locked as
`git+ssh://git@github.com/passbolt/secrets.js.git`. npm needs `git` on the `PATH` and access to
GitHub. If SSH fails with `Permission denied (publickey)`, add an SSH key to your GitHub account,
or make Git use HTTPS for GitHub:

```bash
git config --global url."https://github.com/".insteadOf "ssh://git@github.com/"
```

### `lint:lockfile` reports an invalid host or scheme

`lockfile-lint` only accepts packages from `registry.npmjs.org` and `github.com`, over `https:`
or `git+ssh:`. A registry mirror in your `~/.npmrc` writes other hosts into
`package-lock.json`. Reinstall against the public registry, and do not commit a lockfile with
other hosts:

```bash
npm install --registry=https://registry.npmjs.org/
```

### `'RUST_LOG' is not recognized` on Windows

The `tauri:dev*` scripts use the POSIX `VAR=value command` syntax. Run them from Git Bash or WSL,
or set the variable yourself:

```powershell
$env:RUST_LOG = "warn,passbolt=info"
npx tauri dev
```

### The Tauri CLI reports mismatched Tauri packages

The root lockfile pins `@tauri-apps/api` 2.5.0 and `@tauri-apps/plugin-opener` 2.3.0, while
`Cargo.lock` has `tauri` 2.10.3 and `tauri-plugin-opener` 2.5.3. If the CLI refuses a build
because the npm packages and the crates are not on the same major and minor version, update the
root packages to the minor of the crates:

```bash
npm install @tauri-apps/api@2.10 @tauri-apps/plugin-opener@2.5
```

### `Port 1420 is already in use`

`tauri dev` starts Vite with `strictPort: true` (`vite.config.js`). Stop the other process on port
1420, often a previous `tauri dev` that did not exit.

## Startup

### The app opens on the import screen every time

`determine_initial_mode` (`src-tauri/src/main.rs`) found no readable `account-metadata` entry in
the keyring service `com.passbolt.desktop`.

- **The save failed.** Look for `[BackgroundTopic] Failed to save account: Credential error: ...`
  after the import. On Linux, it means there is no Secret Service, or its collection is locked:
  start GNOME Keyring or KWallet and unlock it, see the prerequisites page of
  [Get started](../getting-started/README.md).
- **The entry is unreadable.** `[Keyring] Failed to parse account metadata: ...` means the JSON
  does not match `AccountMetadata`. Reset the account and import it again.
- **The first sign-in failed.** An account imported in this run is rolled back when
  Background reports `passbolt.background.authentication-error` before any successful sign-in
  (`account_service::rollback_import`, logged as
  `[AccountService] Rolling back import — removing account from keyring`). Import again and check
  the passphrase and the server.

### The window stays blank

Open the DevTools console of the Rendered webview and look for:

| Message | Cause | Fix |
|---|---|---|
| 404 on `.../dist/rendered-MODE.js`, or `[PROTO] 404 asset_path=...` on stderr | The bundle was not built. | `npm run build:webviews`. |
| 404 `Unknown webview origin` | The host is not one of the two UUIDs of this launch, for example a URL kept from a previous run. | Restart the app; never hard-code an origin. |
| 403 `Invalid domain` or `Path traversal detected` | The URL does not end with `.passbolt.localhost`, or contains `..` (also URL-encoded). | Fix the URL the code builds. |
| `Refused to load ... because it violates the following Content Security Policy directive` | A resource outside the CSP of `local_folder_service.rs`. | Load it from the webview's own origin, or change the CSP on purpose (see [Security](../security/README.md)). |
| `Isolation: Blocked command: ...` | The isolation hook (`src/isolation/index.js`) only lets through `plugin:event` `emit`, `listen`, `unlisten` and `plugin:opener` `open_url`. | Do not call other Tauri commands from a webview. |

A workspace that crashed on a missing `_passbolt_data` showed the same blank screen; commit
`cd0c659` made `AppWorkspace` wait for the account data. If it comes back, check that Background
sent the account data after `passbolt.account.set-current`.

### macOS asks for the Keychain password

The app reads `account-metadata` and `account-secret` at startup (`determine_initial_mode` caches
both to ask only once). Click **Always Allow**. A rebuilt, unsigned debug binary may be seen as a
new application and prompt again.

## IPC

### A message never arrives

Look for these Rust log lines (`npm run tauri:dev:debug`):

| Line | Cause | Fix |
|---|---|---|
| `[RenderedTopic] Topic not allowed from Rendered, dropping: TOPIC` | The topic is not in `AllowedTopics`, or it is reserved to Rust and Background. | Add it to a `define_topics!` module and to `models/messaging.rs`, see [Development workflow](development-workflow.md). |
| `[RenderedTopic] Invalid requestId: ID` | The `requestId` is not a lowercase UUID (`is_valid_uuid`). | Generate it with `uuid` v4. |
| `[BackgroundTopic] Unknown non-UUID topic, dropping: TOPIC` | Background sent a topic Rust does not route. | Route it in `BackgroundTopicService::handle`, or send it as a reply on its `requestId`. |
| `[BackgroundTopic] TOPIC without a valid requestId, no answer expected` | A Background request to Rendered without a usable `requestId`. | Send a UUID `requestId`. |
| `[IPC] Failed to parse rendered message` or `background message` | The payload is not an `IpcMessage` JSON object with a `topic`. | Send through `IPCHandler`, not raw `emit`. |

A reply is delivered once: the request id is consumed when the response comes back
(`IpcState::proceed_request_id`). A second reply with the same id is dropped.

Messages Background sends while Rendered is loading are buffered and delivered when Rendered
sends `passbolt.rendered.is-ready`. If Rendered never says it is ready, they never arrive.

### An API call fails with `Unauthorized domain`

Background has no network access of its own: the `connect-src` of its CSP only allows IPC and its
own origin. Every request goes through `passbolt.http.fetch` and `http_fetch_service.rs`, which
only accepts the account's trusted domain and `https://api.pwnedpasswords.com`. Debug builds
print `[HTTP] !!! BLOCKED untrusted domain: URL`. Other hosts are refused on purpose.

### An external link does not open

The Rendered webview may open only the URLs that `capabilities/rendered-webview.json` allows for
`opener:allow-open-url`: `https://help.passbolt.com/*`, `https://www.passbolt.com/*` and
`https://en.wikipedia.org/wiki/Phishing`. Any other `window.open` or `target="_blank"` is denied,
and a navigation outside the webview's origin is cancelled (the Background webview logs
`[NavigationService] Background blocked: URL`).

### The app goes back to the login screen

The session expired: when the Rendered webview is redirected to a path ending with `/auth/login`,
the navigation guard logs `Session expired — triggering logout` and both webviews return to
`auth`. The account stays in the keyring.

## Tests

| Symptom | Cause | Fix |
|---|---|---|
| The 11 tests of `tests/services/keyring_service.rs` fail on Linux | No Secret Service in the session (container, CI, SSH). | Run them on a desktop session, or start `gnome-keyring-daemon` with an unlocked collection. |
| `valid_domain_is_accepted` fails in `tests/security.rs` | The test still uses `.passbolt.local`; `DOMAIN_SUFFIX` is `.passbolt.localhost`. | Update the test. |
| `routes_*_dist_to_embedded_asset` fail | The webviews are not built. | `npm run build:all`. |

## Windows specifics

- WebView2 maps `passbolt://HOST/PATH` to `https://passbolt.HOST/PATH` (`config::browser_url`).
  The suffix is `.passbolt.localhost` because only `*.localhost` hosts are secure contexts in
  Chromium, and the isolation bridge needs `crypto.subtle`. Do not change `DOMAIN_SUFFIX`.
- The account goes to the `PasswordVault`, under **Web Credentials** in Credential Manager.
- WebView2 hardening (`apply_windows_settings`) only logs "not yet implemented" for now.

## Related

- [Testing](testing.md): what each suite needs.
- [Dependencies](dependencies.md): the lockfile lint rules.
- [IPC](../ipc/README.md): how topics are routed and answered.
