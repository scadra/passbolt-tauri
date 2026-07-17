---
title: Browser extension reuse
sidebar_position: 7
---

# Browser extension reuse

This page lists which parts of `passbolt-browser-extension` run in the Background webview, which ones the desktop app replaces, and why.

## How the extension is consumed

The Background app depends on `passbolt-browser-extension` pinned at `5.11.1`, and imports its source files directly from `node_modules`:

```js
import {ResourceEvents} from 'passbolt-browser-extension/src/all/background_page/event/resourceEvents';
import Keyring from "passbolt-browser-extension/src/all/background_page/model/keyring";
```

There is no build of the extension and no manifest. Webpack bundles the imported modules and everything they import, including `openpgp` (`^6.1.1`), which the desktop code never imports itself: all OpenPGP work goes through the extension's services, such as `OpenpgpAssertion`, `CheckPassphraseService`, `VerifyMessageService`, `Keyring` and the decrypt and encrypt services behind the resource and secret controllers.

The extension ships `AppEvents` (`src/all/background_page/event/appEvents.js`), a large module that binds the topics of its main app. The desktop app does not load it. Each `main-*.js` registers only the event modules the mode needs. The comment in `accountRecoveryEvents.js` states the intent: avoid loading `AppEvents` and the events the desktop app does not need.
