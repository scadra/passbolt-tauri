---
title: Get started
sidebar_position: 1
---

# Get started

Install the toolchain, build the two webviews and run Passbolt Desktop on your machine.

Passbolt Desktop is a Tauri v2 application: a Rust binary in `src-tauri/` that embeds two webpack
bundles, `apps/background-webview/dist` and `apps/rendered-webview/dist`. You build the bundles
with npm first, then Tauri compiles the Rust core around them.

```mermaid
flowchart LR
  A["1. Prerequisites: Rust, Node.js, OS libraries"] --> B["2. Installation: clone, npm install"]
  B --> C["3. Build the webviews: webpack"]
  C --> D["4. npm run tauri:dev"]
  D --> E["5. First launch: import, auth, workspace"]
```
