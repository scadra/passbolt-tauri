---
title: Lessons and remaining gaps
sidebar_position: 12
---

# Lessons and remaining gaps

Take away what the port from the Windows app teaches, and the list of what is still to bring over from it.

## What the port teaches

- **The two-webview split was the right base.** Keeping the key and the network out of the visible webview carried over unchanged to three engines. Tauri even tightened it: Background lost its own network access.
- **Reuse beats rewrite for the JavaScript.** 42 of the Background files are byte-identical to the Windows ones, and most of the others differ by a few lines. The integration with the browser extension, its polyfills and controllers came for free.
- **Platform features hide in the native layer.** Much of the Windows app's protection was WebView2 itself: `WebResourceRequested`, `IsWebMessageEnabled`, the sender of a web message, seven settings, the UWP sandbox, clipboard flags. None of them exists in Tauri's cross-platform API, and each needs an explicit replacement or a per-OS implementation.
- **Trust the sender explicitly.** The Windows app got the sender from WebView2. Tauri events have none, so the port added reserved topics and split request IDs, and the security review now points at the event layer itself.
- **Storage is a design choice, not a detail.** Moving from on-disk `localStorage` to memory removed data at rest but added a sync protocol with its own ordering problems (debounce, flush before responses, buffering, recovery of `_passbolt_data`).
- **A fork drifts.** The Windows app kept aligning with each extension release (5.14 to 5.18) after the fork. Without a shared code base, every alignment has to be done twice.
