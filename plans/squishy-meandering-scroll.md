# Plan: security/00 - Tauri Security Design.md

## Context

The security/ vault has seven detailed files (01–07) covering mechanisms specific to this project. There is no document explaining the Tauri **framework** itself — its security philosophy, how it is designed differently from Electron, and what guarantees the framework provides by construction. This file is the conceptual foundation: readers should understand what Tauri gives you before reading how this project uses it.

## Goal

Create `/Users/pierrecolart/Documents/projects/passbolt-desktops/tauri/security/00 - Tauri Security Design.md`.

This document answers: *what is Tauri's security model, how is it designed differently from Electron, and what does it give you for free?*

---

## Document structure

### 1. Threat model Tauri addresses (short intro paragraph)

Before the mechanisms: clarify what Tauri protects against.
- Renderer compromised (XSS, malicious npm dependency) → capabilities + isolation limit the blast radius
- Attacker with local unprivileged access → OS keyring + code signing (OS-level, outside Tauri)
- Network MITM → standard TLS, outside Tauri scope
- Attacker with root / physical access → out of scope

This frames sections 2–5.

### 2. The OS webview model

- Tauri delegates rendering to the OS-provided engine (WKWebView / WebView2 / WebKitGTK). The backend is Rust.
- The renderer has no runtime access to the OS by default — no filesystem, no shell, no network from JS.
- Patching the webview engine is the OS's responsibility, not the app's: WebView2 is pushed via Windows Update, WKWebView via macOS updates, WebKitGTK via the Linux distribution.

### 3. The IPC model

- JS can only call explicitly declared Tauri **commands** (`#[tauri::command]` Rust functions).
- Commands are opt-in: no command is reachable by default.
- No shell, no fs, no http unless the corresponding plugin is added **and** granted via capabilities.
- Commands are strongly typed: arguments are deserialized by `serde` at the Rust boundary. Malformed or mistyped payloads are rejected before the handler runs — unlike a plain `ipcMain.handle` that receives untyped data.

### 4. The capability system (compile-time permissions)

Already documented in detail in [[04 - Capabilities]]. Key point for this doc: capabilities are embedded in the signed binary at build time. They cannot be changed at runtime — not by JS, not by a config file, not without rebuilding and re-signing the app.

### 5. Code signing and notarization

Not a Tauri mechanism, but part of the trust chain the framework assumes:
- macOS: app must be notarized (Gatekeeper + Keychain access requires code-signing entitlements).
- Windows: MSIX or Authenticode signature required for Credential Manager / PasswordVault access.
- Tauri's bundler (`tauri-bundler`) integrates signing into the build pipeline but does not enforce it.
- Without signing, OS-level credential access and Keychain prompts may fail or be blocked.

### 6. What Tauri does NOT solve

- OS webview CVEs apply (WKWebView, WebView2, WebKitGTK bugs are in scope).
- Capabilities only gate Tauri plugin APIs — they do not restrict what the webview engine itself can do natively (JS execution, DOM, Web Storage).
- CSP must be configured by the developer — Tauri does not set a safe default beyond the `tauri.conf.json` fallback.
- The isolation pattern is opt-in — without it, IPC payloads are not encrypted at the JS boundary.
- Signing/notarization is the developer's responsibility.

---

## Update Home.md

Add `- [[00 - Tauri Security Design]] - ...` as the first item in the Security section.

---

## Files to create / modify

| Path | Action |
|---|---|
| `tauri/security/00 - Tauri Security Design.md` | Create |
| `tauri/Home.md` | Prepend entry to Security section |

## Verification

- Electron vs Tauri table present
- Capability system described as compile-time
- Isolation pattern: AES-GCM, session key, sandboxed iframe
- "What Tauri does NOT solve" section present (honest about limits)
- Home.md updated with item 00
