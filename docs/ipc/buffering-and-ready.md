---
title: Buffering and the ready handshake
sidebar_position: 7
---

# Buffering and the ready handshake

This page explains how Rust avoids sending messages to a webview that cannot receive them: the four readiness flags, the message buffer for Rendered, and the handshake that tells each webview the other one is up.

## Why it is needed

Both webviews load asynchronously and reload on every mode change (import, auth, workspace). Background starts writing its storage, and therefore sending `passbolt.background.localstorage-update`, before the React app of Rendered has registered its listeners. A message emitted to a page that is loading is lost, and on macOS an emit into a WKWebView that is navigating can block the main thread.
