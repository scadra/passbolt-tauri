---
title: First launch
sidebar_position: 5
---

# First launch

Import your account kit, sign in with your passphrase and reach the workspace, and see which
mode the app is in at each step.

## Prerequisites

- The app running with `npm run tauri:dev`, see [Run in development](run-in-development.md).
- An **account kit**: a `.passbolt` file exported from the Passbolt browser extension of a user
  who is already set up on a Passbolt server (the styleguide links to the
  [desktop app quickstart](https://www.passbolt.com/docs/user/quickstart/desktop/windows-app/)
  under **Where can I find my account kit ?**).
- The passphrase of that account's private key.
- Network access to the Passbolt server of the account kit.

## How the app picks the first screen

At startup, `determine_initial_mode` in `src-tauri/src/main.rs` reads the `account-metadata`
entry of the OS keyring (service `com.passbolt.desktop`):

- **No account**: mode `import`, Rendered and Background load `index-import.html`.
- **An account**: mode `auth`. The metadata and the secret go to the `CredentialCache` of
  `AppState` (so the keyring prompts at most once), and `metadata.domain` becomes the trusted
  domain of the navigation state.

```mermaid
stateDiagram-v2
  [*] --> Import: no account in the keyring
  [*] --> Auth: account found
  Import --> Auth: account saved to the keyring
  Auth --> Import: first sign-in fails, import rolled back
  Auth --> MFA: server asks for a second factor
  MFA --> Workspace: MFA page redirects
  Auth --> Workspace: signed in
  Workspace --> Auth: sign out or session expired
```

## 1. Import the account kit

The import screen is `AppImport` (`apps/rendered-webview/src/AppImport.js`), which mounts the
`OrchestrateAccountKitImportation` component of `passbolt-styleguide`. Its workflow states are
**Get started**, **Import account kit**, **Verify user passphrase**, **Importing account** and
**Sign in**.

1. Click through **Get started**.
2. Under **Account kit**, click **Select a file**, choose your `.passbolt` file and click
   **Import account**. The Background webview checks the kit
   (`passbolt.background.verify-account-kit`, `verifyAccountKitService.js`): the file must be
   base64, hold an OpenPGP signed message whose content is a valid account kit JSON, and the
   signature must verify.
3. Enter your passphrase. Background checks it against the private key of the kit
   (`passbolt.auth-import.verify-passphrase`).
4. Background imports the account (`passbolt.auth-import.import-account`):
   `ImportAccountController` sends the kit to Rust with the native topic
   `passbolt.background.save-account`.

Rust then runs `account_service::save_account`:

- writes `account-metadata` (JSON: domain, user id, username, names, security token, server and
  user public keys, theme, locale) and `account-secret` (JSON: user id and armored private key) to
  the keyring;
- caches both, sets the trusted domain, switches the mode to `auth` and marks the import as
  pending (`set_import_pending(true)`);
- clears the cookie jar and reloads Rendered and Background on `index-auth.html`. The tray popup
  is not reloaded: it mounts its login screen once the new Background is ready.

## 2. Sign in

When the Background webview of `auth` mode has its listener up, it sends
`passbolt.background.listener-ready`, and Rust answers with the account kit on
`passbolt.account.set-current` (`auth_service::send_account_kit`).

Enter your passphrase on the login screen. Background signs in against the server; every HTTP
request goes through the Rust proxy (`passbolt.http.fetch`), because the CSP of the webviews
allows no network origin but IPC. You can also sign in from the tray: left-click the icon and use
the login screen of the quick access popup; the result is the same.

- **Success**: Background sends `passbolt.auth.after-login` with the passphrase. Rust keeps the
  passphrase in a `Zeroizing` buffer (`AuthState`), clears the pending import and navigates
  Background to `index-workspace.html`.
- **Second factor required**: Background sends `passbolt.auth.redirect-to-mfa`. Rust injects the
  session cookies into the Rendered webview and navigates it to
  `DOMAIN/mfa/verify/PROVIDER?redirect=/` on the server. When the page load of the redirection
  is detected (`mfa_service::has_mfa_completed`), Rust moves on to the workspace.
- **Failure**: Background sends `passbolt.background.authentication-error`. If the account was
  imported during this run and never signed in, `account_service::rollback_import` removes it
  from the keyring and sends Rendered and Background back to `import`. An account that already signed in
  once is never removed by a failed attempt.

## 3. Reach the workspace

```mermaid
sequenceDiagram
  participant R as Rendered
  participant Rust
  participant B as Background
  B->>Rust: passbolt.auth.after-login + passphrase
  Rust->>B: navigate to index-workspace.html
  Rust->>Rust: reload the tray popup on index-tray.html
  B->>Rust: passbolt.background.is-ready
  Rust->>B: passbolt.background.store-passphrase
  Rust->>R: navigate to index-workspace.html
  R->>Rust: passbolt.rendered.is-ready
  Rust->>R: passbolt.background.is-ready
  Rust->>B: passbolt.rendered.is-ready
```

The passphrase is handed over once (`AuthState::take_passphrase`) and Rendered only navigates
after Background booted, so the workspace never starts without its worker. The window then shows
the Passbolt workspace with the `ext_app.min.css` theme.

## 4. Use the tray

Left-click the tray icon: the quick access popup shows your passwords, with search, filters, the
view of a resource and a form to create one. Right-click it for **Open Passbolt**, **Lock** and
**Quit**. See [Tray popup webview](../webviews/tray-webview.md).

## 5. Next launches

The keyring now holds the account, so the app opens directly on the login screen. Signing out
(`passbolt.auth.logout`) or **Lock** clears the session cookies and returns Rendered and Background
to `auth`; the account stays in the keyring. Closing the window keeps you signed in: the app is
still running in the tray.

:::tip
To see the topics go by, run `npm run tauri:dev:debug`: `RenderedTopicService` and
`BackgroundTopicService` log each topic they route at the `debug` level. Message contents are not
logged.
:::

## Next steps

- [Reset the local account](reset-local-account.md): go back to the import screen.
- [IPC and topics](../ipc/README.md): the full list of topics and how they are routed.
- [Security](../security/README.md): the CSP of each mode and what keeps the private key out of
  the visible webview.
