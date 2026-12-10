---
title: Bugs found in the code
sidebar_position: 6
---

# Bugs found in the code

Fix the functional defects found while writing these docs. Each one was read in the code on
`master`; none is a guess.

**Status: proposed.** Items marked "goes with the worker" live in the Background webview and
disappear in [phase 6](migration-phases.md#phase-6-switch-over).

## Webviews

| Bug | Where | Effect | Fix |
|---|---|---|---|
| The locale fetch over IPC never runs | `apps/rendered-webview/src/polyfill/fetchPolyfill.js` matches `\.passbolt\.local\/apps\/rendered-webview\/dist\/`, but the hosts end in `.passbolt.localhost` | Every locale request falls back to the native `fetch`. | Match the `DOMAIN_SUFFIX` of `config.rs`, or build the pattern from it. |
| The Background locale paths point nowhere | `apps/background-webview/webpack.config.js` rewrites them to `https://background.dist/...`, a leftover of the Windows app | The requests go to the HTTP proxy, which allows only the account's domain and the pwned passwords API. Goes with the worker. | Serve the locales from the webview's own origin. |
| `destroy()` declared twice | `apps/background-webview/src/shared/IPCHandler.js`, lines 84 and 230 | The second definition silently wins. Goes with the worker. | Keep one. |
| Each `storage` event fires twice in Rendered | `IPCHandler` and `RenderedWebview` both dispatch it | Listeners run twice per update. | Dispatch from one place. |
| One request in flight per webview | `IPCHandler.request` queues requests; a 1-second timer frees the slot if no answer comes | Requests are serialized per webview, and one that takes more than a second no longer holds the slot, so the next starts before it ends. | Correlate by `requestId` only, without a global slot. |

## IPC and routing

| Bug | Where | Effect | Fix |
|---|---|---|---|
| No buffer towards Background | `BackgroundTopicService` buffers for Rendered only | A message sent to Background while its page loads is dropped. Goes with the worker, which does not reload. | Buffer until `background.is-ready`, as for Rendered. |
| Topics whitelisted but never handled | `passbolt.error` and `passbolt.background.import` | They pass the whitelist and are dropped by both topic services. | Handle them or remove them from `AllowedTopics`. |

## Tests that test the past

| Bug | Where | Effect | Fix |
|---|---|---|---|
| Tests use the old domain suffix | `src-tauri/tests/security.rs`, `tests/services/protocol_service.rs`, `tests/services/webview_service.rs` still use `.passbolt.local` | Assertions such as `valid_domain_is_accepted` no longer match `DOMAIN_SUFFIX = ".passbolt.localhost"`. | Use the constant from `config.rs`. |
| The `IPCHandler` tests test WebView2 | `IPCHandler.test.js` in both apps expect `chrome.webview.postMessage` | They do not cover the Tauri transport; nothing mocks `@tauri-apps/api`. | Mock `@tauri-apps/api/event` and test `emit`, `listen` and `request`. |
| Keyring tests need a real keyring | 11 tests write to the OS keyring | They fail on Linux without a Secret Service, so in most CI runners. | Put the keyring behind a trait and use an in-memory store in tests. |

## Related

- [Quality and tooling](quality-and-tooling.md)
- [Security hardening](security-hardening.md)
- [Webviews](../webviews/README.md)
- [IPC and topics](../ipc/README.md)
