# Passbolt Desktop

Cross-platform password manager built with **Tauri v2** (Rust) + **two isolated webviews** (React UI + headless crypto worker).

## Architecture
1. [[01 - Overview]] - Design decision, dual-webview model, why this architecture
2. [[02 - Structure]] - Project layout: Rust backend, Background webview, Rendered webview
3. [[03 - Webviews]] - Two webviews: what they do, why, platform engines, hardening per OS
4. [[04 - IPC Layer]] - How the two webviews communicate through Rust: events, wire format, forwarding
5. [[05 - Topic System]] - 33 topic modules, `define_topics!` macro, `AllowedTopics` whitelist
6. [[06 - Routing]] - How `RenderedTopicService` and `BackgroundTopicService` dispatch messages
7. [[07 - Protocol Handler]] - `passbolt://` custom scheme, `rust-embed` assets, dynamic HTML
8. [[08 - State]] - `AppState` decomposition: 5 substates, mutex strategy, thread safety
9. [[09 - Security Layers]] - CSP generation, isolation iframe, navigation guards, platform hardening
10. [[10 - JavaScript Layer]] - IPCHandler, WebviewStorage, polyfill stack, entry points
11. [[11 - Build & Config]] - Webpack, Cargo, tauri.conf.json, capabilities
12. [[12 - Dependencies]] - Rust and JS dependencies, maintainers, rationale
13. [[13 - Downloads]] - Data URL over IPC, Rust writes to ~/Downloads, filename sanitization, no dialog
14. [[14 - HTTP Service]] - fetch() polyfill, reqwest proxy, domain whitelist, cookie lifecycle, SSRF prevention

## Security
- [[00 - Tauri Security Design]] - Tauri's security model: OS webview, IPC, capabilities, code signing, limits
- [[01- Isolation Pattern]] - Sandboxed iframe between frontend and Rust, AES-GCM encryption, command filtering
- [[02 - CSP]] - Dynamic CSP per webview × mode, static fallback, platform URL differences
- [[03 - Webview Hardening]] - DevTools, context menu, keyboard shortcuts, script dialogs, autofill, host objects
- [[04 - Capabilities]] - Tauri permission layer, no shell access, rendered vs background capability sets
- [[05 - Navigation Guards]] - Origin confinement, MFA exception, session expiry detection, new window whitelist
- [[06 - Memory Security]] - Zeroize, passphrase relay, AccountSecret ZeroizeOnDrop, CredentialCache scoped access
- [[07 - Credential Storage]] - OS keyring backends, two entries, PasswordVault vs CredWrite, debug files

## Features
- [[01 - Login]] - Auth flow, 2-hop passphrase relay, credential caching, mode transitions
- [[02 - MFA]] - MFA branch during login, mfa_active flag, server page navigation, completion detection
- [[03 Logout]] - User-initiated logout, cookie clear, Auth mode transition
- [[04 - Session Expired]] - Navigation guard detects server 302, reuses logout path, session expiry dialog
- [[05 - Storage]] - Storage layers, cross-webview sync via IPC, debounce, what survives reload
- [[06 - Resources]] - Resource CRUD, all IPC topics, storage sync flow, decrypt on demand
- [[07 - Folders]] - Folder CRUD, move, move-strategy dialog (Background→Rendered special routing)
- [[08 - Tags]] - Tag CRUD, add to resources, no dedicated storage key
- [[09 - Users]] - User CRUD: list, create, update, delete, avatar, invite, sync
- [[10 - Roles]] - Role list, local storage cache, usage in user forms
- [[11 - User Settings]] - Theme, locale, MFA setup, password generator, grid layout, passphrase policies
- [[12 - Import]] - Account import (first-run, AppMode::Import, OS keyring write), resource import (CSV/KeePass)
- [[13 - Export]] - Fetch + decrypt + format + Data URL → Rust writes to ~/Downloads, no dialog
- [[14 - System Tray]] - Native tray icon, close-to-tray Windows fix, quick-access popup, clipboard auto-clear in Rust
