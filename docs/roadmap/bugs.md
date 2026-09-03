---
title: Bugs found in the code
sidebar_position: 6
---

# Bugs found in the code

Fix the functional defects found while writing these docs. Each one was read in the code of this
branch; none is a guess.

**Status: proposed**, except the rows marked **Done**: passbolt-desktop fixed them. Items marked
"goes with the worker" live in the Background webview and disappear in
[phase 6](migration-phases.md#phase-6-switch-over).

## Webviews

| Bug | Where | Effect | Fix | Status |
|---|---|---|---|---|
| The locale fetch over IPC never runs | `apps/rendered-webview/src/polyfill/fetchPolyfill.js` matches `\.passbolt\.local\/apps\/rendered-webview\/dist\/`, but the hosts end in `.passbolt.localhost` | Every locale request of Rendered and of the tray popup falls back to the native `fetch`. | Match the `DOMAIN_SUFFIX` of `config.rs`, or build the pattern from it. | Proposed |
| The Background locale paths point nowhere | `apps/background-webview/webpack.config.js` rewrites them to `https://background.dist/...`, a leftover of the Windows app | The requests go to the HTTP proxy, which allows only the account's domain and the pwned passwords API. Goes with the worker. | Serve the locales from the webview's own origin. | Proposed |
| `destroy()` declared twice | `apps/background-webview/src/shared/IPCHandler.js` | The second definition silently won. | One definition is left. | **Done** |
| Each `storage` event fires twice in Rendered | `IPCHandler._handleEarlyStorageSync` dispatches an `Event("storage")`, then `RenderedWebview.handleLocalStorageUpdate` dispatches a `StorageEvent` for the same update | Listeners run twice per update. | Dispatch from one place. | Proposed |
| One request in flight per webview | `IPCHandler.request` in both apps: `_maxConcurrentRequests = 1`, a 1-second timer frees the slot if no answer comes | Requests are serialized per webview, and one that takes more than a second no longer holds the slot, so the next starts before it ends. | Correlate by `requestId` only, without a global slot. | Proposed |
| A mount guard that guards nothing | `AppWorkspace.isReady()` in `apps/rendered-webview/src/AppWorkspace.js` is `async`, so `this.isReady() && ...` is always truthy | The workspace mounts whether `_passbolt_data` is there or not. It works because the data is already in `sessionStorage`; if it is not, the screen stays blank. See [Reverted in favour of desktop](../desktop/reverted-in-favour-of-desktop.md). | Keep the result in the component state, or remove the guard. | Proposed |

## IPC and routing

| Bug | Where | Effect | Fix | Status |
|---|---|---|---|---|
| No buffer towards Background | `handlers::forward_to_background` drops the message with a warning when Background's page is not loaded | A message sent to Background while its page loads, from Rendered or from the tray popup, is lost. Goes with the worker, which does not reload. | Buffer until `passbolt.background.is-ready`, as for Rendered and the tray. | Proposed |
| Topics whitelisted but never handled | `passbolt.error` and `passbolt.background.import` | Both are reserved, so Rendered and the tray may not send them; from Background they reach no case of `BackgroundTopicService` and are dropped as unknown non-UUID topics. | Handle them or remove them from `AllowedTopics`. | Proposed |
| Tray topics never handled | `passbolt.tray.show-popup`, `passbolt.tray.lock-session` | They pass the whitelist and are forwarded to Background, which has no listener for them. | Handle them in Rust or remove them. | Proposed |
| The tray popup is not reloaded on logout | `reset_for_navigation` clears `tray_ready` on every navigation, but only `auth_service::redirect_to_workspace` reloads the popup; `navigate_both_webviews` (logout, the tray's **Lock**, session expiry, `passbolt.tab.reload`) does not | The popup does not say `passbolt.tray.is-ready` again, so the storage updates of the new mode, a `localstorage-clear` included, stay in `pending_messages_tray`, and the popup may keep showing the workspace it had. To confirm by opening the popup after **Lock**. | Reload the popup in `navigate_both_webviews` too, as `redirect_to_workspace` does. | Proposed |

## Tests

| Bug | Where | Effect | Fix | Status |
|---|---|---|---|---|
| Tests used the old domain suffix | `src-tauri/tests/security.rs` and the protocol and webview tests | Assertions no longer matched `DOMAIN_SUFFIX = ".passbolt.localhost"`. | The tests use `.passbolt.localhost`. | **Done** |
| The `IPCHandler` tests tested WebView2 | `IPCHandler.test.js` in both apps | They did not cover the Tauri transport. | Rendered mocks `@tauri-apps/api/event`; Background mocks `window.__TAURI_INTERNALS__` (`test/polyfill/tauriPolyfill.js`). | **Done** |
| Keyring tests need a real keyring | 11 tests in `src-tauri/tests/services/keyring_service.rs` write to the OS keyring | They fail on Linux without a Secret Service. The GitLab job `test:rust` now starts `gnome-keyring` under `dbus-launch`, so CI passes; a developer machine without one still fails. | Put the keyring behind a trait and use an in-memory store in tests. | In progress |

## Related

- [Quality and tooling](quality-and-tooling.md)
- [Security hardening](security-hardening.md)
- [Webviews](../webviews/README.md)
- [IPC and topics](../ipc/README.md)
