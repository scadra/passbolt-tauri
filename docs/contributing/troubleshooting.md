---
title: Troubleshooting
sidebar_position: 6
---

# Troubleshooting

Find the cause of a build, startup, keyring, IPC or test problem from the message you see.

Start with more logs: run `npm run tauri:dev:debug` and open the DevTools console of the webview
involved (debug builds open both). Most problems leave a line in one of the two.

## Build and install

### `folder '.../apps/rendered-webview/dist' does not exist`

The `#[derive(RustEmbed)]` structs of `src-tauri/src/services/protocol_service.rs` embed
`apps/rendered-webview/dist`, `src`, `img` and `apps/background-webview/dist`, and refuse to
compile when a folder is missing. Build the webviews first:

```bash
npm run build:all
```

This applies to `cargo build`, `cargo test`, `cargo clippy` and `tauri dev` alike.

### `npm install` fails on `secrets-passbolt`

`passbolt-browser-extension` depends on `github:passbolt/secrets.js#v2.0.1`, locked as
`git+ssh://git@github.com/passbolt/secrets.js.git`. npm needs `git` on the `PATH` and access to
GitHub. If SSH fails with `Permission denied (publickey)`, add an SSH key to your GitHub account,
or make Git use HTTPS for GitHub:

```bash
git config --global url."https://github.com/".insteadOf "ssh://git@github.com/"
```

### `lint:lockfile` reports an invalid host or scheme

`lockfile-lint` only accepts packages from `registry.npmjs.org` and `github.com`, over `https:`
or `git+ssh:`. A registry mirror in your `~/.npmrc` writes other hosts into
`package-lock.json`. Reinstall against the public registry, and do not commit a lockfile with
other hosts:

```bash
npm install --registry=https://registry.npmjs.org/
```

### `'RUST_LOG' is not recognized` on Windows

The `tauri:dev*` scripts use the POSIX `VAR=value command` syntax. Run them from Git Bash or WSL,
or set the variable yourself:

```powershell
$env:RUST_LOG = "warn,passbolt=info"
npx tauri dev
```

### The Tauri CLI reports mismatched Tauri packages

The root lockfile pins `@tauri-apps/api` 2.5.0 and `@tauri-apps/plugin-opener` 2.3.0, while
`Cargo.lock` has `tauri` 2.10.3 and `tauri-plugin-opener` 2.5.3. If the CLI refuses a build
because the npm packages and the crates are not on the same major and minor version, update the
root packages to the minor of the crates:

```bash
npm install @tauri-apps/api@2.10 @tauri-apps/plugin-opener@2.5
```

### `Port 1420 is already in use`

`tauri dev` starts Vite with `strictPort: true` (`vite.config.js`). Stop the other process on port
1420, often a previous `tauri dev` that did not exit.
