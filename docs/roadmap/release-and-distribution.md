---
title: Release and distribution
sidebar_position: 8
---

# Release and distribution

Get Passbolt Desktop ready to ship: signed, minified, named, and updatable.

**Status: proposed.** `tauri build` produces bundles for every target today, but none of the
points below is covered yet.

| Item | Today | Next | Status |
|---|---|---|---|
| Production bundles | Both `webpack.config.js` set `mode: 'development'`: the release binary embeds unminified bundles with source maps (`inline-source-map` for Rendered, `cheap-module-source-map` for Background). | `mode: 'production'` for release builds, no source maps in the binary. | Proposed |
| macOS signing | No signing identity, no notarization: Gatekeeper warns. | A Developer ID, the hardened runtime and notarization in the release job. | Proposed |
| Windows signing | No certificate: SmartScreen warns. | Authenticode signing of the installer and the binary. | Proposed |
| Product name and identifier | `productName` is `passbolt-desktops` and `identifier` `com.passbolt-desktops.app`, while the keyring service is `com.passbolt.desktop`. | One identity, decided before the first public release: changing the keyring service later loses the stored accounts. | Proposed |
| Crate metadata | `Cargo.toml` keeps the template `authors` and an empty `license`. | Passbolt SA, `AGPL-3.0`. | Proposed |
| Release builds without debug output | `[MFA_PERF]` lines and the raw payload of a parse error reach stderr in release builds. | Gate them (see [security hardening](security-hardening.md)). | Proposed |
| Linux | Native webview hardening is a stub; the worker's sandbox targets macOS and Windows first. | Decide whether Linux is supported for the first release. | Proposed |
| The worker binary | Does not exist yet. | Bundled with `bundle.externalBin`, signed with the app, launched from an absolute path. | Planned |
| Updates | No update mechanism is configured. | Decide on Tauri's updater plugin with signed update manifests, or the OS stores. | Proposed |

## Related

- [Release builds](../getting-started/release-builds.md)
- [Security hardening](security-hardening.md)
- [Quality and tooling](quality-and-tooling.md)
