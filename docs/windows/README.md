---
title: From the Windows app
sidebar_position: 1
---

# From the Windows app

Understand where Passbolt Desktop comes from: the Passbolt Windows application, and what the Tauri port kept, changed, improved or lost.

Passbolt Desktop did not start from a blank page. It is a port of the Passbolt Windows app (`passbolt-windows`), a C# UWP application published on the Microsoft Store that hosts two WebView2 controls: a visible **Rendered** webview and a hidden **Background** webview that runs the browser extension's code. The Tauri app keeps that design, the same topic names, the same JavaScript apps and the same keyring entries, and moves the native side from C# to Rust so it runs on macOS, Windows and Linux. Since the move to the code of [passbolt-desktop](../desktop/README.md), it also has what the Windows app never had: a system tray and a third webview, the quick access popup.

```mermaid
flowchart LR
  subgraph Windows["Previous Windows app: C# UWP"]
    WC["MainController + BackgroundTopic / RenderedTopic"]
    WR["Rendered WebView2"]
    WB["Background WebView2"]
  end
  subgraph Tauri["Passbolt Desktop: Rust + Tauri v2"]
    TC["RenderedTopicService + BackgroundTopicService + tray_service"]
    TR["Rendered webview"]
    TT["Tray popup webview: new"]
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

The Windows sources quoted here are those of `passbolt-windows` at version 2.16.0 (package manifest), aligned with browser extension 5.18. The Tauri app embeds browser extension 5.11.1: some differences come from the Windows app having moved on since the fork, and the pages say so. The Tauri side is the code of this branch: passbolt-desktop with the security fixes of the old `master` on top.

## Pages

| Page | What it covers |
|---|---|
| [The Windows app](windows-app-architecture.md) | The starting point: UWP bootstrap, the two WebView2 controls, virtual hosts and origins, generated index pages, modes, the startup sequence. |
| [Windows app messaging](windows-app-messaging.md) | `chrome.webview.postMessage`, the `IPC` envelope, `AllowedTopics.cs`, `BackgroundTopic` and `RenderedTopic`, request IDs, buffering, the RBAC rewrite. |
| [Windows app network, storage and security](windows-app-network-and-security.md) | The `WebResourceRequested` proxy, cookies, CSP, navigation guards, MFA and Duo, WebView2 settings, the Credential Locker, clipboard, downloads, packaging, tests. |
| [Side-by-side comparison](architecture-comparison.md) | One big table, from the runtime to the tests, with a verdict per row. |
| [What improved, what regressed](improvements-and-regressions.md) | The verdicts gathered in four lists, with the reason behind each. |
| [IPC and topics compared](ipc-and-topics-compared.md) | Transport, envelope, routing, whitelists, and the exhaustive diff of the topic lists. |
| [Security model compared](security-compared.md) | Isolation, CSP, reserved topics, resource filtering, navigation, hardening, secrets. |
| [Storage, credentials and network compared](storage-credentials-network-compared.md) | `localStorage` against the in-memory store, the Credential Locker against the keyring, the HTTP proxy and the cookies, clipboard and downloads. |
| [JavaScript code reused](webview-code-reuse.md) | File-by-file diff of the Windows webview sources and `apps/*`: what is identical, what was adapted, what is missing. |
| [Porting map](porting-map.md) | Every Windows class and its Tauri module. |
| [Lessons and remaining gaps](lessons-and-gaps.md) | What the port teaches, and what is still to port from the Windows app. |

## Six differences to remember

1. **Platforms.** The Windows app is UWP and WebView2 only. The Tauri app runs on WebView2, WKWebView and WebKitGTK from one Rust code base.
2. **Network.** Windows intercepted every request of the webviews with `WebResourceRequested` and proxied the server calls with `HttpClient`. Tauri gives the webviews no network at all: Background calls `passbolt.http.fetch` and Rust sends the request with `reqwest`.
3. **IPC trust.** Windows trusted any whitelisted topic from either webview. Tauri adds the isolation hook, per-webview listeners, reserved topics Rendered may not send, and one-shot request IDs split by direction.
4. **Storage.** Windows wrote the extension's storage to the real, on-disk `localStorage` of both webviews. Tauri keeps it in memory and copies it to Rendered over IPC.
5. **Hardening.** Windows disabled seven WebView2 settings (devtools, swipe, context menus, accelerator keys, password autosave, host objects, script dialogs) and filtered every resource by context. The Tauri app now turns off the same seven, plus zoom, pinch zoom, the status bar and general autofill (`webview_security::apply_windows_settings`); it has no per-context resource filter, only the CSP.
6. **Tray.** The Windows app is a single window that quits when closed. The Tauri app hides to the tray on close (and on minimize on Windows), and its tray menu offers **Open Passbolt**, **Lock** and **Quit**, with a quick access popup on left click.

## Related

- [Introduction](../README.md)
- [passbolt-desktop](../desktop/README.md)
- [Architecture](../architecture/README.md)
- [Security](../security/README.md)
- [Roadmap](../roadmap/README.md)
