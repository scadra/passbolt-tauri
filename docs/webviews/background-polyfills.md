---
title: Background polyfills
sidebar_position: 4
---

# Background polyfills

This page describes, API by API, how the Background webview fakes the WebExtensions environment the browser extension code expects, and where each shim stops.

The extension code calls `chrome.*` and `browser.*` as it would in a Chrome or Firefox extension. A Tauri webview is a plain page: none of these APIs exist. The files in `apps/background-webview/src/polyfill/` create them, in the order the entry points import them (see [Background webview](background-webview.md)).
