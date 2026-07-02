---
title: Run in development
sidebar_position: 4
---

# Run in development

Build the two webviews, start the app with `tauri dev` and choose how much the Rust core logs.

## Prerequisites

- The dependencies installed as in [Installation](installation.md).
- Port `1420` free on `localhost` (see below why).

## 1. Build the webviews

```bash
npm run build:webviews
```

`build:webviews` runs `npm run build` (webpack) in `apps/background-webview`, then in
`apps/rendered-webview`, without `npm install`. Use `npm run build:all` instead the first time or
after a dependency change.
