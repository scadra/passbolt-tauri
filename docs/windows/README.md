---
title: From the Windows app
sidebar_position: 1
---

# From the Windows app

Understand where Passbolt Desktop comes from: the Passbolt Windows application, and what the Tauri port kept, changed, improved or lost.

Passbolt Desktop did not start from a blank page. It is a port of the Passbolt Windows app (`passbolt-windows`), a C# UWP application published on the Microsoft Store that hosts two WebView2 controls: a visible **Rendered** webview and a hidden **Background** webview that runs the browser extension's code. The Tauri app keeps that design, the same topic names, the same JavaScript apps and the same keyring entries, and moves the native side from C# to Rust so it runs on macOS, Windows and Linux.

```mermaid
flowchart LR
  subgraph Windows["Previous Windows app: C# UWP"]
    WC["MainController + BackgroundTopic / RenderedTopic"]
    WR["Rendered WebView2"]
    WB["Background WebView2"]
  end
  subgraph Tauri["Passbolt Desktop: Rust + Tauri v2"]
    TC["RenderedTopicService + BackgroundTopicService"]
    TR["Rendered webview"]
    TB["Background webview"]
  end
  WR -- "JS apps reused" --> TR
  WB -- "JS apps reused" --> TB
  WC -- "rewritten in Rust" --> TC
```

## What you will find here

Every page reads "previous Windows app, then Tauri". For each difference it says **why** it changed and gives a verdict:

| Verdict | Meaning |
|---|---|
| **Improved** | The Tauri version is safer, more correct or more portable, with no real cost. |
| **Changed** | Different mechanism, same result. |
| **Trade-off** | Better on one axis, worse on another. |
| **Regressed** | The Windows app did it, the Tauri app does not do it yet, or does it less well. |

The Windows sources quoted here are those of `passbolt-windows` at version 2.16.0 (package manifest), aligned with browser extension 5.18. The Tauri app embeds browser extension 5.11.1: some differences come from the Windows app having moved on since the fork, and the pages say so.
