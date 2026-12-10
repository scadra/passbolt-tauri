---
title: JavaScript code reused
sidebar_position: 10
---

# JavaScript code reused

See which parts of the webview code of Passbolt Desktop come straight from the Windows app, which were adapted for Tauri, and which the Windows app has gained since the fork.

`apps/background-webview` started as a copy of `passbolt/Webviews/Background` of the Windows app, and `apps/rendered-webview` as a copy of `passbolt/Webviews/Rendered`. The folder layout, the file names, the controllers, the polyfills and the entry points (`index-import.js`, `index-auth.js`, `index-workspace.js`) are the same. The comparison below was made file by file with `cmp` and `diff` on `src/`, `test/` and the entry points.
