---
title: Modes
sidebar_position: 5
---

# Modes

This page describes the three modes of the application, the bundles each one loads, and how the application moves from one to another.

## The three modes

`AppMode` (`src-tauri/src/state/app_mode.rs`) has three values. The current one is kept in `NavigationState.current_mode`.

| Mode | Purpose | Rendered app | Background main | Stylesheet |
|---|---|---|---|---|
| `Import` | First launch: import an account kit | `AppImport` | `MainImport` (`src/main-import.js`) | `ext_authentication.min.css` |
| `Auth` | Sign in with the passphrase, then MFA | `AppAuthentication` | `MainAuth` (`src/main-auth.js`) | `ext_authentication.min.css` |
| `Workspace` | The password workspace | `AppWorkspace` | `MainWorkspace` (`src/main-workspace.js`) | `ext_app.min.css` |

A mode is a pair of pages. Each webview loads its own `index-MODE.html`:

| Mode | Rendered page and bundle | Background page and bundle |
|---|---|---|
| Import | `apps/rendered-webview/index-import.html`, `dist/rendered-import.js` | `apps/background-webview/index-import.html`, `dist/background-import.js` |
| Auth | `apps/rendered-webview/index-auth.html`, `dist/rendered-auth.js` | `apps/background-webview/index-auth.html`, `dist/background-auth.js` |
| Workspace | `apps/rendered-webview/index-workspace.html`, `dist/rendered-workspace.js` | `apps/background-webview/index-workspace.html`, `dist/background-workspace.js` |

The HTML pages do not exist on disk: `ProtocolService` generates them, and the mode comes from the requested file name (`parse_index_mode()`), not from the state. See [The passbolt:// protocol](protocol-and-content-serving.md).

## What each Background main does

| Main | On start | Registers |
|---|---|---|
| `MainImport` | Clears `localStorage` | `AuthImportEvents` (`passbolt.background.verify-account-kit`, `passbolt.auth-import.verify-passphrase`, `passbolt.auth-import.import-account`), `PownedPasswordEvents` |
| `MainAuth` | Waits for `passbolt.account.set-current`, clears `localStorage` except the `resourceGridUserSetting-*` keys, runs `DesktopSetAccountController` | `AuthEvents`, `ConfigEvents`, `LocaleEvents`, `DesktopEvents`, `OrganizationSettingsEvents` |
| `MainWorkspace` | Listens for the account kit at once, initialises storage and `Config`, checks the account (`ensureWorkspaceAccount`), republishes `_passbolt_data` | 34 event groups from the extension and the desktop, then sends `passbolt.background.is-ready`, starts the session check loop, `KeepSessionAliveService` and the alarms |

## Transitions

```mermaid
stateDiagram-v2
  [*] --> Import: no account in the keyring
  [*] --> Auth: account in the keyring
  Import --> Auth: passbolt.background.save-account
  Auth --> Import: passbolt.background.authentication-error while import_pending
  Auth --> Workspace: passbolt.auth.after-login
  Auth --> MFA: passbolt.auth.redirect-to-mfa
  MFA --> Workspace: redirect to the domain root
  Workspace --> Auth: passbolt.auth.logout
  Workspace --> Auth: passbolt.auth.after-logout then passbolt.tab.reload
  Workspace --> Auth: navigation to /auth/login
  Workspace --> Workspace: passbolt.tab.reload
```

MFA is not a mode: the mode stays `Auth` while the Rendered webview shows the server's MFA page.

| Transition | Trigger | Rust function | Mode set | Webviews navigated |
|---|---|---|---|---|
| Import to auth | Background sends `passbolt.background.save-account` | `account_service::save_account()` | `Auth` | Both |
| Auth to import | Background sends `passbolt.background.authentication-error` and `import_pending` is true | `account_service::rollback_import()` | `Import` | Both |
| Auth to workspace | Background sends `passbolt.auth.after-login` | `auth_service::after_login()`, then `redirect_to_workspace()` | `Workspace` | Background first, Rendered when Background is ready |
| Auth to MFA | Background sends `passbolt.auth.redirect-to-mfa` | `auth_service::require_mfa()` | unchanged | Rendered, to the server |
| MFA to workspace | Rendered navigates to the root of the trusted domain | `navigation_service::handle_mfa_completed_from_page_load()` | `Workspace` | Background first, Rendered when Background is ready |
| Workspace to auth, logout | Background sends `passbolt.auth.logout` | `auth_service::logout()` | `Auth` | Both |
| Session expired | Background sends `passbolt.auth.after-logout` | `auth_service::after_logout()` | `Auth` | None until the user clicks; then `passbolt.tab.reload` navigates both |
| Session expired, server redirect | Rendered tries to open `.../auth/login` | `rendered_navigation_starting()` calls `auth_service::logout()` | `Auth` | Both |
| Reload | Rendered sends `passbolt.tab.reload` | `navigation_service::navigate_to_current_mode()` | unchanged | Both |
