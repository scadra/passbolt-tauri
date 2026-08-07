# Tauri Security Design

Tauri is a framework for building native desktop applications with a web frontend and a Rust backend. Its security model is built on a single principle: **the renderer has no access to the OS by default**. Every capability must be explicitly granted.

---

## Threat model

What Tauri is designed to contain:

- **Compromised renderer** (XSS, malicious npm dependency) — capabilities and the isolation pattern limit the blast radius to what the developer explicitly permitted
- **Local unprivileged attacker** — OS-level credential storage and code signing provide protection; Tauri assumes the OS access control model
- **Network MITM** — standard TLS; outside Tauri's scope
- **Root or physical access** — out of scope for any application-level framework

---

## The OS webview model

Tauri does not bundle a browser engine. It uses the OS-native webview:

| Platform | Engine |
|---|---|
| macOS | WKWebView (WebKit) |
| Windows | WebView2 (Chromium-based, via Microsoft) |
| Linux | WebKitGTK |

The renderer process is a sandboxed webview with no inherent access to the filesystem, shell, or network beyond what the browser engine allows. There is no Node.js runtime in the renderer.

**Patch responsibility**: updating the webview engine is the OS's job, not the app's. WebView2 is distributed via Windows Update, WKWebView via macOS system updates, WebKitGTK via the Linux distribution. This means the app does not need to ship a new binary to receive webview security patches — but it also means the app cannot control when those patches are applied.

---
