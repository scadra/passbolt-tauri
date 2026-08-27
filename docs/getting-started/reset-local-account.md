---
title: Reset the local account
sidebar_position: 6
---

# Reset the local account

Remove the stored account so that the next launch starts again on the account kit import screen.

## What is stored, and where

`src-tauri/src/services/keyring_service.rs` keeps the account in two entries of the OS credential
store, under the service name `com.passbolt.desktop` (`KeyringService::default()`):

| Entry | Constant | Contents |
|---|---|---|
| `account-metadata` | `METADATA_KEY` | JSON of `AccountMetadata`: `domain`, `user_id`, `username`, `first_name`, `last_name`, `security_token` (`code`, `color`, `textcolor`), `server_public_armored_key`, `user_public_armored_key`, `theme`, `locale`. |
| `account-secret` | `SECRET_KEY` | JSON of `AccountSecret`: `user_id` and `user_private_armored_key`, the armored, passphrase-protected private key. |

| OS | Backend | Entry |
|---|---|---|
| macOS | Keychain, `keyring` crate with `apple-native` | Generic password, service `com.passbolt.desktop`, account `account-metadata` or `account-secret`. |
| Linux | Secret Service over D-Bus, `keyring` crate with `sync-secret-service` and `crypto-rust` | Item with the attributes `service` = `com.passbolt.desktop` and `username` = the entry name. |
| Windows | WinRT `PasswordVault`, `windows` crate | Resource = the entry name, user name = `com.passbolt.desktop`. |

The app decides its mode from `account-metadata` only: as long as that entry exists, it boots in
`auth`.

:::note
The service name `com.passbolt.desktop` is not the bundle identifier of `tauri.conf.json`
(`com.passbolt-desktops.app`). Look for the former in your credential store.
:::

:::caution
Older notes mention a `debug-credentials` folder under `~/.local/share/com.passbolt.desktop/`
for debug builds. The current code has no such fallback: debug and release builds both use the OS
credential store.
:::

## macOS

Run the script of the root `package.json`:

```bash
npm run account:delete:macos
```

It runs:

```bash
security delete-generic-password -s com.passbolt.desktop -a account-metadata
security delete-generic-password -s com.passbolt.desktop -a account-secret
echo 'Account deleted from keychain'
```

You can also open **Keychain Access**, search for `com.passbolt.desktop` and delete both items.

## Linux

```bash
secret-tool clear service com.passbolt.desktop username account-metadata
secret-tool clear service com.passbolt.desktop username account-secret
```

Or delete both items in **Seahorse** (Passwords and Keys) or **KWalletManager**.

## Windows

The entries are Web Credentials of the `PasswordVault`. Open **Credential Manager**, then
**Web Credentials**, and remove the two entries whose user name is `com.passbolt.desktop`. Or, in
PowerShell:

```powershell
[void][Windows.Security.Credentials.PasswordVault, Windows.Security.Credentials, ContentType = WindowsRuntime]
$vault = New-Object Windows.Security.Credentials.PasswordVault
foreach ($resource in "account-metadata", "account-secret") {
  $vault.Remove($vault.Retrieve($resource, "com.passbolt.desktop"))
}
```

## What the app removes by itself

- **Failed first sign-in**: `account_service::rollback_import` calls
  `KeyringService::remove_account()` when Background reports `passbolt.background.authentication-error`
  and the account was imported during this run and never signed in.
- **Sign out**: keeps the account. `auth_service::logout` clears the session cookies
  (`CookieState`) and goes back to `auth`.

There is no "remove this account" action in the app today.

## Restart

Quit the app with **Quit** in the tray menu (closing the window only hides it), or stop
`tauri dev` with `Ctrl+C`, and run `npm run tauri:dev` again. With no `account-metadata` entry,
`determine_initial_mode` returns `AppMode::Import` and the log shows:

```text
Initial mode: Import
```

## Related

- [First launch](first-launch.md): the import, auth and workspace flow.
- [Security](../security/README.md): how the account and the passphrase are protected in memory.
