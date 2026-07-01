---
title: Installation
sidebar_position: 3
---

# Installation

Clone the repository and install the npm dependencies of the root and of both webviews.

## Prerequisites

- The toolchain of [Prerequisites](prerequisites.md): Rust 1.80+, Node.js and npm, Git, and the
  system libraries of your OS.
- Network access to the npm registry and to `github.com` (one transitive dependency is a Git
  repository, see below).

## 1. Clone the repository

```bash
git clone <REPOSITORY_URL> passbolt-tauri
cd passbolt-tauri
```

You get one repository with three npm projects and one Cargo crate:

```text
passbolt-tauri/
├── package.json              # root: Tauri CLI, Vite, the tauri:dev scripts
├── vite.config.js            # dev server on port 1420 (Tauri template)
├── src/isolation/            # Tauri isolation iframe (index.html, index.js)
├── apps/
│   ├── background-webview/   # hidden worker: passbolt-browser-extension + openpgp
│   │   ├── package.json
│   │   ├── index-import.js   # one webpack entry per mode
│   │   ├── index-auth.js
│   │   ├── index-workspace.js
│   │   └── src/              # controllers, services, polyfills, IPCHandler
│   └── rendered-webview/     # visible UI: React 17 + passbolt-styleguide
│       ├── package.json
│       ├── index-*.js
│       ├── fonts/  img/
│       └── src/
├── src-tauri/                # Rust core (crate "passbolt")
│   ├── Cargo.toml  tauri.conf.json  build.rs
│   ├── capabilities/         # background-webview.json, rendered-webview.json
│   ├── icons/
│   ├── src/                  # config, services, state, topics, models
│   └── tests/
├── docs/                     # these pages
└── website/                  # the Docusaurus site that publishes docs/
```
