	      ____                  __          ____
	     / __ \____  _____ ____/ /_  ____  / / /_
	    / /_/ / __ `/ ___/ ___/ __ \/ __ \/ / __/
	   / ____/ /_/ (__  |__  ) /_/ / /_/ / / /_
	  /_/    \__,_/____/____/_.___/\____/_/\__/

	Open source password manager for teams
	(c) 2025 Passbolt SA
	https://www.passbolt.com

## License

Passbolt - Open source password manager for teams

(c) 2025 Passbolt SA

This program is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General
Public License (AGPL) as published by the Free Software Foundation version 3.

The name "Passbolt" is a registered trademark of Passbolt SA, and Passbolt SA hereby declines to grant a trademark
license to "Passbolt" pursuant to the GNU Affero General Public License version 3 Section 7(e), without a separate
agreement with Passbolt SA.

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied
warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along with this program. If not,
see [GNU Affero General Public License v3](http://www.gnu.org/licenses/agpl-3.0.html).

## About passbolt

Passbolt is an open source password manager for teams. It allows to securely share and store credentials.
For instance, the wifi password of your office, or the administrator password of a router, or your organisation social
media account password, all of them can be secured using Passbolt.

You can try a demo of passbolt at [https://demo.passbolt.com](https://demo.passbolt.com).

## About Passbolt Desktop

The Passbolt desktop application for macOS, Windows and Linux, built with [Tauri v2](https://v2.tauri.app).

[![Documentation](https://github.com/scadra/passbolt-tauri/actions/workflows/docs.yml/badge.svg)](https://github.com/scadra/passbolt-tauri/actions/workflows/docs.yml)
[![Docs](https://img.shields.io/badge/docs-scadra.github.io-d40101)](https://scadra.github.io/passbolt-tauri/)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](http://www.gnu.org/licenses/agpl-3.0.html)

A Rust core hosts three isolated webviews and a system tray:

| Webview | Role |
|---|---|
| Rendered (visible) | Draws the Passbolt interface with the React components of `passbolt-styleguide`. No network access, no private key. |
| Tray popup (on tray click) | The quick access: search, copy and create resources from the tray icon, with `ExtQuickAccess` of `passbolt-styleguide`. Same restrictions as Rendered. |
| Background (hidden) | Runs the code of `passbolt-browser-extension` and OpenPGP.js behind polyfills of the WebExtensions APIs. Holds the private key; reaches the server only through Rust. |

The tray icon's menu offers **Open Passbolt**, **Lock** and **Quit**; closing the window hides it
to the tray. Every message between the webviews goes through Rust, on one channel pair per
webview, and Rust checks it against a whitelist of topics. Each webview loads
from its own random origin with a Content Security Policy built for its mode, and the account is stored in the OS
keyring (macOS Keychain, Windows PasswordVault, Linux Secret Service).

# Contributing

Please check [Contributing](docs/contributing/README.md) for the workflow, the conventions, the tests and the
dependencies.

## Reporting a security Issue

If you've found a security related issue in Passbolt, please don't open an issue on GitHub. Follow our responsible disclosure process: https://www.passbolt.com/docs/contribute/security/vulnerability/.

# Quick how-to

```bash
# Prerequisites: Rust 1.80+, Node.js LTS and the Tauri v2 system packages of your OS
npm install

# Install and build both webviews, needed before the first run
npm run build:all

# Start the app (RUST_LOG=warn,passbolt=info), or with more logs
npm run tauri:dev
npm run tauri:dev:debug

# Run the tests (CI runs the same in .gitlab-ci.yml)
cargo test --manifest-path=src-tauri/Cargo.toml
(cd apps/background-webview && npm test)
(cd apps/rendered-webview && npm test)
```

## Documentation

The documentation is in [`docs/`](docs/README.md), also published as a site on
[GitHub Pages](https://scadra.github.io/passbolt-tauri/):

- [Get started](docs/getting-started/README.md): [prerequisites](docs/getting-started/prerequisites.md),
  [installation](docs/getting-started/installation.md), [run in development](docs/getting-started/run-in-development.md),
  [first launch](docs/getting-started/first-launch.md), [reset the local account](docs/getting-started/reset-local-account.md),
  [release builds](docs/getting-started/release-builds.md)
- [Architecture](docs/architecture/README.md): [overview](docs/architecture/overview.md),
  [startup sequence](docs/architecture/startup-sequence.md), [modes](docs/architecture/modes.md),
  [the passbolt:// protocol](docs/architecture/protocol-and-content-serving.md),
  [application state](docs/architecture/application-state.md), [account lifecycle](docs/architecture/account-lifecycle.md)
- [IPC and topics](docs/ipc/README.md): [traffic overview](docs/ipc/overview.md),
  [wire envelope](docs/ipc/wire-envelope.md), [request and response](docs/ipc/request-response.md),
  [topic catalog](docs/ipc/topic-catalog.md), [add a topic](docs/ipc/add-a-topic.md)
- [Webviews](docs/webviews/README.md): [Background](docs/webviews/background-webview.md),
  [polyfills](docs/webviews/background-polyfills.md), [storage sync](docs/webviews/storage-sync.md),
  [Rendered](docs/webviews/rendered-webview.md), [bundling](docs/webviews/bundling.md)
- [Rust services](docs/services/README.md): [authentication and account](docs/services/auth-and-account.md),
  [keyring](docs/services/keyring-and-credentials.md), [HTTP fetch and cookies](docs/services/http-fetch-and-cookies.md),
  [MFA](docs/services/mfa.md), [models](docs/services/models.md), [test suite](docs/services/testing.md)
- [Security](docs/security/README.md): [threat model](docs/security/threat-model.md),
  [webview isolation](docs/security/webview-isolation.md), [Content Security Policy](docs/security/content-security-policy.md),
  [secrets lifecycle](docs/security/secrets-lifecycle.md), [network access](docs/security/network-access.md)
- [From the Windows app](docs/windows/README.md): [architecture comparison](docs/windows/architecture-comparison.md),
  [what improved, what regressed](docs/windows/improvements-and-regressions.md), [porting map](docs/windows/porting-map.md)
- [passbolt-desktop](docs/desktop/README.md): why the code is now passbolt-desktop's,
  [what came from it](docs/desktop/what-came-from-desktop.md) (the tray among others),
  [the fixes kept on top](docs/desktop/fixes-kept-on-top.md),
  [the fixes reverted in its favour](docs/desktop/reverted-in-favour-of-desktop.md)
- [Roadmap](docs/roadmap/README.md): [Rust worker](docs/roadmap/rust-worker.md),
  [migration phases](docs/roadmap/migration-phases.md), [passbolt-sdk work](docs/roadmap/passbolt-sdk.md),
  [security hardening](docs/roadmap/security-hardening.md), [desktop integration](docs/roadmap/desktop-integration.md),
  [bugs](docs/roadmap/bugs.md), [quality and tooling](docs/roadmap/quality-and-tooling.md)
- [Contributing](docs/contributing/README.md): [development workflow](docs/contributing/development-workflow.md),
  [conventions](docs/contributing/conventions.md), [testing](docs/contributing/testing.md),
  [dependencies](docs/contributing/dependencies.md), [troubleshooting](docs/contributing/troubleshooting.md),
  [writing the docs](docs/contributing/writing-the-docs.md)

# Credits

https://www.passbolt.com/credits
