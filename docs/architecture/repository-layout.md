---
title: Repository layout
sidebar_position: 3
---

# Repository layout

This page lists every top-level folder of the repository and every module of the Rust crate, so you know where to look.

## Top-level folders and files

| Path | Content |
|---|---|
| `apps/background-webview/` | The hidden webview: three entry points `index-import.js`, `index-auth.js`, `index-workspace.js`, its `src/` (controllers, events, polyfills, services, `shared/IPCHandler.js`), Jest tests, and a webpack config that writes `dist/background-{import,auth,workspace}.js`. |
| `apps/rendered-webview/` | The visible webview: three entry points, `src/` (`AppImport.js`, `AppAuthentication.js`, `AppWorkspace.js`, components, polyfills, `js/Stylesheet.js`, `shared/IPCHandler.js`), `img/`, `fonts/`, and a webpack config that writes `dist/rendered-{import,auth,workspace}.js` plus `dist/themes/`, `dist/fonts/` and `dist/locales/`. |
| `src/isolation/` | The Tauri isolation application: `index.html` and `index.js`, which defines `window.__TAURI_ISOLATION_HOOK__`. |
| `src-tauri/` | The Rust crate (see below), `tauri.conf.json`, `capabilities/`, `icons/`, `build.rs`, `tests/`. |
| `docs/` | This documentation, as Markdown. |
| `website/` | The Docusaurus site that publishes `docs/` (`docusaurus.config.js`, `sidebars.js`). |
| `.github/workflows/docs.yml` | Builds the site on each change of `docs/` or `website/` and deploys it to GitHub Pages from `master`. |
| `tauri/` | Earlier notes (`Home.md`, `architecture/`, `security/`). |
| `plans/` | Working notes of past changes. |
| `public/` | Default Vite images (`tauri.svg`, `vite.svg`). |
| `package.json` | Root scripts: `tauri:dev`, `tauri:dev:debug`, `tauri:dev:trace`, `tauri:dev:release`, `build:all`, `build:webviews`, `account:delete:macos`. |
| `vite.config.js` | Vite dev server on port 1420, used by `beforeDevCommand` of `tauri.conf.json`. |
| `CLAUDE.md` | Notes for AI assistants. Parts of it predate the split of the services; the code wins. |
