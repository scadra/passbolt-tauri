---
title: Reverted in favour of desktop
sidebar_position: 4
---

# Reverted in favour of desktop

See the five fixes of the old `master` that this branch reverted, the problem each one solved, and
how passbolt-desktop solves the same problem without them.

Four of them belong to one change on `master`: a second way to carry the account data from the
auth mode to the workspace. passbolt-desktop does not need it, and each of the four changes its
boot sequence, which works. The fifth replaced the server key verification flow, of which this
branch keeps only the part desktop lacked.

## The account data across the navigation

When you sign in, both webviews leave the auth mode and load the workspace pages. Each page starts
with an empty in-memory store. The workspace needs `_passbolt_data`, the account configuration
(trusted domain, user, theme, locale) the auth mode stored.

```mermaid
sequenceDiagram
  participant BG as Background
  participant Rust
  participant RV as Rendered
  Note over BG,RV: auth mode: the account kit is stored, _passbolt_data written
  BG->>BG: storagePolyfill also writes _passbolt_data to sessionStorage
  BG->>Rust: passbolt.background.localstorage-update
  Rust->>RV: passbolt.rendered.localstorage-update
  RV->>RV: IPCHandler writes it to renderedStore and sessionStorage, before any listener
  Note over BG,RV: navigation to the workspace pages
  BG->>BG: Config.init reads _passbolt_data from the sessionStorage fallback
  RV->>RV: WebviewStorage reads it from the sessionStorage fallback
  RV->>RV: AppWorkspace mounts with the account data
```

This is how passbolt-desktop does it, and the code is the same on this branch:

| Webview | Write | Read after the navigation |
|---|---|---|
| Background | `apps/background-webview/src/polyfill/storagePolyfill.js` writes `_passbolt_data` to the in-memory `Map` and to `sessionStorage` | The same polyfill reads the `Map` first, then `sessionStorage` |
| Rendered | `_handleEarlyStorageSync` in `apps/rendered-webview/src/shared/IPCHandler.js` writes each update to `renderedStore`, and `_passbolt_data` to `sessionStorage`, as soon as it arrives | `apps/rendered-webview/src/shared/WebviewStorage.js` and `src/js/Stylesheet.js` read `sessionStorage` when the store is empty |

`sessionStorage` lives as long as the webview, so it survives a navigation inside the same window
and goes away when the app quits.

## The five reverts

| Fix on master | Problem it solved on master | Why it is reverted | How passbolt-desktop solves it | Revert |
|---|---|---|---|---|
| `caaf8bb` fix(workspace): send the account data to Rendered again | Rendered lost its copy of `_passbolt_data` across the navigation, so the workspace background wrote it again to trigger the storage sync. | Writing the data again from the workspace background changes a boot sequence that works. | Both webviews mirror `_passbolt_data` in `sessionStorage`, and Rendered stores it as soon as it arrives. | `78d35fe` |
| `cd0c659` fix(rendered): wait for the account data before mounting the workspace | `AppWorkspace.isReady()` returns a promise, always truthy, so the app context could mount without `_passbolt_data` and crash on its config: a blank screen. The fix waited for the data, and said `passbolt.rendered.is-ready` at once when it was missing. | Saying `passbolt.rendered.is-ready` early changes the readiness handshake desktop relies on. | The data is in `renderedStore` and `sessionStorage` before `AppWorkspace` mounts. Rendered says it is ready when the first `resources` update arrives (`RenderedWebview.handleLocalStorageUpdate`). | `118ebc1` |
| `1e31792` fix(workspace): set the account up from the account kit when it is missing | When the configuration did not survive in `sessionStorage`, `initWorkspace` failed with "Trusted domain is not set", no listener was registered, and every request of the UI went unanswered. The fix listened for the account kit Rust sends on `passbolt.background.listener-ready` and set the account up from it. | Waiting for the account kit before registering the listeners changes a boot sequence that works. | The storage polyfill's `sessionStorage` fallback keeps the configuration, so `MainWorkspace.initStorage` finds the trusted domain. | `5fa7894` |
| `63399aa` refactor(account): store the account kit apart from announcing readiness | Split `exec` of `desktopSetAccountController.js` so `initAccount` stored the kit without emitting `passbolt.background.is-ready`, for the fix above. It also removed `console.log` calls that printed the account kit, private key included. | `initAccount` only served the workspace boot from the account kit, which is not kept. | passbolt-desktop had already removed those `console.log` calls. | `72ea1b0` |
| `0b3736e` fix(auth): verify the server key with the desktop controller | `passbolt.auth.verify-server-key` used the browser extension's controller, which needs a browser tab when the server does not know the account. The fix switched to `AuthVerifyServerKeyDesktopController`, which also signs out and retries when a session is still open. | Signing out and retrying changes a flow that works in passbolt-desktop. | The flow stays the browser extension's. Only the case that crashed is changed: `DesktopServerKeyVerifier` reports an `AccountNotFoundError` (see [Fixes kept on top](fixes-kept-on-top.md#server-key-verification)). | `6fdb5b9` |

On `feat/passbolt-desktop`, each fix and each revert is split into several small commits, one per
file or function; the hashes above are those of `master` and of
`backup/passbolt-desktop-83-commits`.

## If the problem comes back

The reverted fixes were written for real failures seen on `master`. If you see one of them on this
branch, it means the `sessionStorage` path failed:

| Symptom | Where to look |
|---|---|
| Blank workspace after sign in | Whether `_passbolt_data` is in `sessionStorage` of Rendered; `AppWorkspace.isReady()` does not guard the mount, since a promise is always truthy. |
| No answer to any request of the workspace, "Trusted domain is not set" in the Background console | Whether `_passbolt_data` is in `sessionStorage` of Background before `MainWorkspace.initStorage`. |
| `TypeError` on `tab.id` at sign-in | Not expected any more: `DesktopServerKeyVerifier` handles it. |

The reverted commits stay in the history: `git show caaf8bb cd0c659 1e31792 63399aa 0b3736e`
shows the code to bring back.

## Related

- [Fixes kept on top](fixes-kept-on-top.md)
- [Bugs found in the code](../roadmap/bugs.md)
- [Storage sync](../webviews/storage-sync.md)
