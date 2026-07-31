# Passbolt Desktop

The Passbolt desktop application for macOS, Windows and Linux, built with
[Tauri v2](https://v2.tauri.app). A Rust core hosts two isolated webviews: a visible React
interface and a hidden worker that runs the Passbolt browser extension and OpenPGP.js. Every
message between them goes through Rust, which checks it against a whitelist of topics.

**Documentation: https://scadra.github.io/passbolt-tauri/** (sources in [`docs/`](docs/README.md)).

## Quick start

```bash
npm install
npm run build:all   # install and build both webviews, needed before the first run
npm run tauri:dev   # start the app
```

See [prerequisites](docs/getting-started/prerequisites.md) for the Rust toolchain and the system
packages of each OS.

## Read next

- [Architecture](docs/architecture/README.md): the two webviews, the modes, the startup.
- [IPC and topics](docs/ipc/README.md): how messages travel and which topics exist.
- [Security](docs/security/README.md): isolation, CSP, secrets, network access.
- [Contributing](docs/contributing/README.md): workflow, conventions, tests, dependencies.

## License

AGPL-3.0. Passbolt is a registered trademark of Passbolt SA.
