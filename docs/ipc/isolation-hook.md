---
title: Isolation hook and capabilities
sidebar_position: 12
---

# Isolation hook and capabilities

This page describes the two filters every IPC message passes in JS before it reaches Rust: the Tauri isolation hook and the capabilities of each webview.

## The isolation pattern

`src-tauri/tauri.conf.json` turns on the Tauri isolation pattern:

```json title="src-tauri/tauri.conf.json"
"security": {
  "pattern": {
    "use": "isolation",
    "options": { "dir": "../src/isolation" }
  },
  "csp": null
}
```

Tauri loads `src/isolation/index.html` in a sandboxed iframe of each webview. Every call from the page to the Tauri core goes through `window.__TAURI_ISOLATION_HOOK__` in `src/isolation/index.js` first. When the hook returns `null`, the call is dropped.

`main.rs` reads the isolation scheme from `context.pattern()` at startup and stores it in `NavigationState` (`set_isolation_schema`), so that the CSP can allow the iframe in `frame-src`.
