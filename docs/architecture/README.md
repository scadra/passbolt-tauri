---
title: Architecture
sidebar_position: 1
---

# Architecture

This section explains how Passbolt Desktop is put together, from `main()` to a signed-in workspace.

Passbolt Desktop is a Tauri v2 application. A Rust process hosts two webviews: **Rendered**, the visible window with the React interface of `passbolt-styleguide`, and **Background**, a hidden window that runs `passbolt-browser-extension` and OpenPGP.js and holds the private key. The two webviews never talk directly. Each emits messages to Rust, which checks who sent them and what they are, then forwards them or handles them itself. Rust also serves every page from the binary through a `passbolt://` protocol, keeps the account in the OS keyring, and proxies every API request Background makes to the Passbolt server.

The application runs in one of three modes, **import**, **auth** and **workspace**, each with its own pair of pages. Changing mode means navigating both webviews.
