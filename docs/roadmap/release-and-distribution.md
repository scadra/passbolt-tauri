---
title: Release and distribution
sidebar_position: 8
---

# Release and distribution

Get Passbolt Desktop ready to ship: signed, minified, named, and updatable.

**Status: proposed.** `tauri build` produces bundles for every target, and the GitLab pipeline has
macOS and Windows build jobs ready, but none of the points below is covered yet.

| Item | Today | Next | Status |
|---|---|---|---|
| Production bundles | Both `webpack.config.js` set `mode: 'development'`: the release binary embeds unminified bundles with source maps (`inline-source-map` for Rendered and the tray, `cheap-module-source-map` for Background), and `Logger` stays on since `NODE_ENV` is not `production`. | `mode: 'production'` for release builds, no source maps in the binary. | Proposed |
| Release builds in CI | `.build:macos` (`dmg`, `app`) and `.build:windows` (`msi`, `nsis`) exist in `.gitlab-ci.yml` but are hidden jobs: no macOS or Windows runner. | Enable them, or build on GitHub Actions. | Proposed |
| macOS signing | No signing identity, no notarization: Gatekeeper refuses the app, and `scripts/unquarantine-macos.command` removes the quarantine flag by hand. | A Developer ID, the hardened runtime and notarization in the release job; then drop the script. | Proposed |
| Windows signing | No certificate: SmartScreen warns. | Authenticode signing of the installer and the binary. | Proposed |
| Product name and identifier | `productName` is `passbolt-desktops` and `identifier` `com.passbolt-desktops.app`, while the keyring service is `com.passbolt.desktop`. | One identity, decided before the first public release: changing the keyring service later loses the stored accounts. | Proposed |
| Crate metadata | `Cargo.toml` keeps the template `authors` and an empty `license`. | Passbolt SA, `AGPL-3.0`. | Proposed |
| Release builds without debug output | `[MFA_PERF]` lines and the raw payload of a parse error reach stderr in release builds; `env_logger` is initialized in every build. | Gate them (see [security hardening](security-hardening.md)). | Proposed |
| Tauri features | `test` and `devtools` are enabled on the `tauri` crate for every build. | `test` for tests only; `devtools` for debug builds only. | Proposed |
| Linux | Native webview hardening is a stub; under GNOME the tray icon needs the AppIndicator extension; the worker's sandbox targets macOS and Windows first. | Decide whether Linux is supported for the first release. | Proposed |
| The worker binary | Does not exist yet. | Bundled with `bundle.externalBin`, signed with the app, launched from an absolute path. | Planned |
| Updates | No update mechanism is configured. | Decide on Tauri's updater plugin with signed update manifests, or the OS stores. | Proposed |

## Related

- [Release builds](../getting-started/release-builds.md)
- [Security hardening](security-hardening.md)
- [Quality and tooling](quality-and-tooling.md)
