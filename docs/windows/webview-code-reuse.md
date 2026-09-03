---
title: JavaScript code reused
sidebar_position: 10
---

# JavaScript code reused

See which parts of the webview code of Passbolt Desktop come straight from the Windows app, which were adapted for Tauri, and which the Windows app has gained since the fork.

`apps/background-webview` started as a copy of `passbolt/Webviews/Background` of the Windows app, and `apps/rendered-webview` as a copy of `passbolt/Webviews/Rendered`. The folder layout, the file names, the controllers, the polyfills and the entry points (`index-import.js`, `index-auth.js`, `index-workspace.js`) are the same. The comparison below was made file by file with `cmp` and `diff` on `src/`, `test/` and the entry points.

## Summary

| Webview | Identical files | Adapted files | Only in Windows | Only in Tauri |
|---|---|---|---|---|
| Background | 42 | 46 | 14 | 4 |
| Rendered | 4 | 12 | 4 | 4 |

These counts were taken on the old `master`. passbolt-desktop then adapted more files (the IPC handlers, `AppWorkspace.js`, `authEvents.js`, the mains), added the files of the tray popup and many tests, and dropped `workspaceAccountService.js`: see the table [Only in the Tauri app](#only-in-the-tauri-app).

The Windows app depends on `passbolt-browser-extension` 5.18 and `passbolt-styleguide` 5.18.2; Passbolt Desktop on 5.11.1 and 5.11.3. Many adapted files differ only because the Windows app was updated for the newer extension.

## Reused as is

Identical in both repositories, among others:

- Background controllers: `authLogoutController.js`, `desktopPassphraseStorageController.js`, `desktopRenderedIsReadyController.js`, `downloadUserPublicKeyController.js`, `exportResourcesFilesController.js`, `importAccountController.js`, `updatePrivateKeyController.js`, `verifyPassphraseController.js`.
- Background events: `accountRecoveryEvents.js`, `authImportEvents.js`, `desktopEvents.js`, `passwordExpiryEvents.js`, `rbacEvents.js`, `userPassphrasePolicies.js`.
- Background models and services: `models/currentUser.js`, `models/passboltData.js`, `models/settings.js`, `services/authImportStorageService.js`, `services/verifyAccountKitService.js`, `entity/AuthImportEntity/authImportEntity.js`, `enumerations/appEventEnumeration.js`.
- Background polyfill: `desktopPolyfill.js`.
- Rendered: `components/OrchestrateLoginBoxMain.js`, `contexts/ResourcesWebviewContext.js`, `polyfill/dragAndDropPolyfill.js`.
- Tests and fixtures: `IPCHandler.test.js` of Background, `IPCHander.test.data.js` of both, `test/polyfill/chromePolyfill.js`, most controller tests.

**Verdict: Improved** (for the port). Reusing the code kept the extension integration that the Windows team had already debugged, and kept both apps close enough to share fixes.

## Adapted for Tauri

| File | Previous Windows app | Tauri | Why |
|---|---|---|---|
| `src/shared/IPCHandler.js` (both) | `chrome.webview.postMessage` and `addEventListener("message")`; one instance per `new IPCHandler()` | `@tauri-apps/api/event` `emit` and `listen`; singleton `IPCHandler.getInstance()`; one request at a time; storage flush before responses; early storage sync in Rendered; log redaction | The transport changed; one instance per webview avoids duplicate listeners. |
| `src/polyfill/storagePolyfill.js` | `localStorage` | In-memory `Map`, `sessionStorage` for `_passbolt_data`, 50 ms batching, `_flush()` | See [Storage, credentials and network compared](storage-credentials-network-compared.md). |
| `src/polyfill/cookiePolyfill.js`, `runtimePolyfill.js` and other polyfills | Plain objects | Same, then `Object.freeze(window.chrome.cookies)` or `window.chrome.runtime` | Extension code cannot replace the polyfills afterwards. |
| `index-*.js` of Background | Polyfills only | Also imports `browserSecurityPolyfill.js` and `fetchPolyfill.js` | Keyboard and context menu blocking in JS; `fetch` over IPC. |
| `src/main-workspace.js` | Creates `new IPCHandler()`, listens to `SiteSettingsEvents`, `PasskeyVerificationPreferenceEvents`, `UserSettingsLegacyEvents` | Waits for the account kit (`waitForAccountKit`), `ensureWorkspaceAccount`, `publishAccountData`; listens to `OrganizationSettingsEvents` | The kit is sent by Rust once the listener is ready; `_passbolt_data` must be republished because storage is not persisted. The event list follows the extension version. |
| `src/controllers/desktopAuthenticateController.js` | `FindSiteSettingsService`; rejects the `webauthn` MFA provider ("not available in the UWP AppContainer"); saves a server key accepted on the login page | `OrganizationSettingsModel.getOrFind(true)`; no passkey case; no server key replacement | Extension 5.11 against 5.18. |
| `src/js/Stylesheet.js` (Rendered) | Theme URL on `https://rendered.dist/Rendered/dist/themes/`; reads `localStorage`; themes include `sakura` and `layette` | Relative `/apps/rendered-webview/dist/themes/`; reads `sessionStorage`; four themes | New asset origin and storage; the two themes came with newer styleguides. |
| `src/shared/WebviewStorage.js` (Rendered) | `localStorage` | `renderedStore`, then `sessionStorage` | Storage model. |
| `src/AppWorkspace.js`, `AppAuthentication.js`, `AppImport.js` | `AppWorkspace` mounts `WorkspaceGate` and `HandleSessionExpired` | Waits for `_passbolt_data` before mounting, says `is-ready` early | Storage model and boot order. |

Some adapted files still carry debugging output, for example `console.log` calls in `Stylesheet.js` and around `navigator.clipboard.writeText` in `main-workspace.js`.

**Verdict: Changed.** The adaptations follow from the transport and the storage model; none changes what the extension code does.

## Only in the Tauri app

| File | Role |
|---|---|
| `apps/background-webview/src/polyfill/fetchPolyfill.js` | `window.fetch` over `passbolt.http.fetch` |
| `apps/*/src/polyfill/browserSecurityPolyfill.js` | Blocks browser shortcuts and the native context menu |
| `apps/*/src/shared/Logger.js` | Console output gated on `NODE_ENV`, from passbolt-desktop |
| `apps/rendered-webview/index-tray.js` | The tray quick access popup: `ExtQuickAccess` of `passbolt-styleguide`, from passbolt-desktop |
| `apps/rendered-webview/src/topics/trayTopics.js` | The tray topics, mirror of `src-tauri/src/topics/tray_topics.rs` |
| `apps/background-webview/test/polyfill/tauriPolyfill.js` | Mocks `window.__TAURI_INTERNALS__` for Jest |
| `apps/rendered-webview/src/polyfill/browserPolyfill.js` | Sets `window.chrome.webview = true`: the styleguide detects the desktop app by this property, which WebView2 provided natively in the Windows app |
| `apps/rendered-webview/src/polyfill/externalLinkPolyfill.js` | Opens allowed external links with the opener plugin |
| `apps/rendered-webview/src/polyfill/fetchPolyfill.js` | Routes `fetch` of `passbolt://` assets (the locales) through `passbolt.rendered.asset-fetch`, because WKWebView blocks `fetch` on custom schemes |

## Only in the Windows app (not ported yet)

All were added to the Windows app after the fork, while aligning with extension 5.14 to 5.18.

| File | Role | Added in |
|---|---|---|
| `Background/src/controllers/getSiteSettingsDesktopController.js` (+ test) | Site settings without the extension's local storage services | `PB-53542`, 5.14 alignment |
| `Background/src/events/siteSettingsEvents.js` | Listens to `passbolt.site-settings.*` | `PB-53542` |
| `Background/src/controllers/getLocaleDesktopController.js`, `updateLocaleDesktopController.js` (+ tests) | Locale read, and locale update that also notifies the native app | Alignment work |
| `Background/src/controllers/updateThemeDesktopController.js` (+ test) | Theme update that keeps the theme in the legacy data and notifies the native app | `PB-56680`, 5.18 alignment |
| `Background/src/controllers/updateSecurityTokenDesktopController.js` (+ test) | Security token update that notifies the native app | Alignment work |
| `Background/src/services/locale/findLocaleService.js` (+ tests) | Locale lookup | Alignment work |
| `Rendered/src/components/WorkspaceGate.js`, `DisplayResourcesDesktopWorkspace.js` | Remounts the resources workspace once the resource types arrive | `PB-52292` |
| `Rendered/src/components/HandleSessionExpired.js`, `NotifyExpiredSession.js` | Desktop session-expired dialog whose sign-in button sends `passbolt.tab.reload` | `PB-53786` |

**Verdict: Regressed** until ported. They fix real behaviours (session expiry redirection, grid columns, theme persistence) and come with the topics listed in [IPC and topics compared](ipc-and-topics-compared.md).

## Related

- [IPC and topics compared](ipc-and-topics-compared.md)
- [Porting map](porting-map.md)
- [Webviews of Passbolt Desktop](../webviews/README.md)
