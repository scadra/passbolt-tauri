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
