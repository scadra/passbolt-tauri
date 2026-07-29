---
title: Key verification
sidebar_position: 11
---

# Key verification

See how the app checks the server's identity at sign-in, and how Rust checks a rotated private key before it replaces the one in the keyring.

## Verify the server key

The server's OpenPGP public key is saved with the account at import, in `account-metadata.server_public_armored_key`. At sign-in, the Rendered auth app asks Background to verify the server with `passbolt.auth.verify-server-key`. Rust only routes the message; the check runs in the Background webview, with the browser extension's GPGAuth code.

| Topic | Background controller | Role |
|---|---|---|
| `passbolt.auth.verify-server-key` | `AuthVerifyServerKeyDesktopController` (`apps/background-webview/src/controllers/authVerifyServerKeyDesktopController.js`) | Runs the extension's `AuthVerifyServerKeyController`: GPGAuth verify stage against the stored server key. |
| `passbolt.auth.get-server-key` | Extension `GetServerKeyController` | Fetches the key the server presents now. |
| `passbolt.auth.replace-server-key` | Extension `ReplaceServerKeyController` | Accepts a new server key after the user confirms. |

The desktop controller adds two behaviours to the extension's:

- If the server says `x-gpgauth-authenticated should be set to false during the verify stage`, it logs the session out with `AuthModel.logout()` and verifies again.
- `DesktopServerKeyVerifier.onVerifyError` turns a `no user associated` error into an `AccountNotFoundError` ("The server does not know this account anymore...") instead of handing the page over to the server, as the extension does in a browser tab.

All of these requests go through the Rust HTTP proxy, so they only reach the trusted domain (see [Network access](network-access.md)).

:::note
Rust has no topic that writes `server_public_armored_key` back to the keyring. Whatever `ReplaceServerKeyController` saves stays in the Background webview's storage polyfills; Rust does not update the `account-metadata` entry, which keeps the server key recorded at import.
:::
