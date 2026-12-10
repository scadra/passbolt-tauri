---
title: Side-by-side comparison
sidebar_position: 5
---

# Side-by-side comparison

Compare the previous Windows app and Passbolt Desktop aspect by aspect, with the reason for each change and a verdict.

The verdicts are defined in [From the Windows app](README.md): **Improved**, **Changed**, **Trade-off**, **Regressed**. Windows paths are in `passbolt-windows`, Tauri paths in this repository.

## The architecture that did not change

Both apps share the same skeleton, and that is the main thing the port kept:

```mermaid
flowchart LR
  RV["Rendered webview: React UI, no network, no key"]
  N["Native layer: C# then Rust"]
  BG["Background webview: browser extension + OpenPGP.js, holds the key"]
  OS[("OS secret store")]
  S[("Passbolt server")]
  RV -- "topic messages" --> N
  N -- "topic messages" --> BG
  BG -- "topic messages" --> N
  N -- "topic messages" --> RV
  N --- OS
  N -- "HTTPS on behalf of Background" --> S
```

- Two webviews, one visible and one hidden, never talking directly.
- Topics named `passbolt.AREA.VERB`, a whitelist, and responses whose topic is the request ID.
- Three modes, `import`, `auth` and `workspace`, each with its own pair of bundles and its own CSP.
- The same two secret entries, `account-metadata` and `account-secret`, in the OS store.
- The same JavaScript apps, polyfills and desktop controllers (see [JavaScript code reused](webview-code-reuse.md)).
