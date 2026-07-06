---
title: The passbolt:// protocol
sidebar_position: 6
---

# The passbolt:// protocol

This page explains how both webviews get their HTML, scripts, styles, fonts and images from the binary through the custom `passbolt://` protocol.

## Why a custom protocol

- **Nothing on disk.** The bundles are embedded in the executable with `rust-embed`, so they cannot be swapped after installation.
- **One origin per webview.** Each webview gets its own host, so the browser engine treats them as two unrelated sites.
- **A CSP per page.** The index page is generated on each request with a Content Security Policy that depends on the webview and the mode.
