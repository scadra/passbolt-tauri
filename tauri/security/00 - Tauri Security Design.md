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

## The IPC model

The renderer cannot call arbitrary Rust code. JS can only invoke functions that are:

1. Declared on the Rust side with `#[tauri::command]`
2. Registered in the app builder via `.invoke_handler(tauri::generate_handler![...])`
3. Permitted by the capability system for the window making the call

Nothing is reachable by default. No shell, no filesystem, no HTTP client — unless the corresponding plugin is added to `Cargo.toml` *and* granted in a capability file.

**Strong typing at the boundary.** Command arguments are deserialized by `serde` before the handler runs. A payload with a wrong type, a missing field, or an unexpected structure is rejected at deserialization — the handler never sees it. This is enforced by the type system, not by manual validation.

---

## The capability system

Capabilities are JSON files in `src-tauri/capabilities/`. They declare which Tauri plugin APIs each window is allowed to call. They are read at build time by `tauri-build` and compiled into the binary.

**They cannot be changed at runtime.** Not by JS, not by a config file dropped next to the binary, not without rebuilding and re-signing the app. A capability granted at build time is the ceiling — there is no way to expand it at execution time.

Each capability file specifies:
- `windows`: which webview windows the capability applies to
- `permissions`: which plugin commands are allowed

`plugin:shell` is a separate opt-in plugin. If no capability file lists a `shell:*` permission, no window in the app can execute shell commands — regardless of what the JS code attempts.

See [[04 - Capabilities]] for the specific grants in this project.

---

## Code signing and notarization

Not a Tauri mechanism, but an assumption the framework makes about the deployment environment:

**macOS** — The app must be code-signed and notarized. Gatekeeper enforces this at launch. Keychain access for the app's keychain items requires a valid code signature; unsigned builds may trigger Keychain permission prompts or be denied entirely.

**Windows** — MSIX packaging or Authenticode signing is required for reliable access to the Credential Manager / PasswordVault APIs. Unsigned sideloaded apps may face additional OS restrictions.

Tauri's bundler (`tauri-bundler`) integrates signing into the build pipeline — it calls `codesign` / `notarytool` on macOS and can sign MSIX on Windows — but does not enforce that signing is configured. An unsigned development build will not have the same OS-level guarantees as a signed release build.

---

## What Tauri does not solve

- **OS webview CVEs**: bugs in WKWebView, WebView2, or WebKitGTK are in scope for attackers. Tauri has no control over the engine's security.
- **Web Storage and DOM**: capabilities only gate Tauri plugin APIs. They do not prevent JS from reading `localStorage`, manipulating the DOM, or using `IndexedDB`.
- **CSP defaults**: Tauri does not configure a restrictive CSP automatically. The `tauri.conf.json` `csp` field only applies if the developer sets it, and only as a static fallback. A missing or permissive CSP is the developer's mistake to make.
- **Isolation is opt-in**: without the isolation iframe, IPC payloads travel unencrypted between the renderer and Rust within the process. A compromised dependency can read and forge commands. See [[01 - Isolation Pattern]].
- **Signing is the developer's responsibility**: Tauri provides the tooling but not the certificates or the enforcement.
