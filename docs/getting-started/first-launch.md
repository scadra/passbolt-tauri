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

- **No account**: mode `import`, both webviews load `index-import.html`.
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
- reloads **both** webviews on `index-auth.html`.
