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
