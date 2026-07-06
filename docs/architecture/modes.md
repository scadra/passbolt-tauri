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

## How a mode switch works

Every switch does the same three things:

1. Call `state.reset_for_navigation()`: all ready and page-loaded flags go back to `false`, `mfa_active` to `false`, and `pending_messages` is emptied.
2. Set the new mode with `state.navigation.set_mode()`.
3. Navigate one or both webviews with `handlers::navigate_webview(app, label, url)` to `build_webview_url(webview, uuid, mode)`.

```rust title="src-tauri/src/services/navigation_service.rs"
pub fn navigate_both_webviews(app: &AppHandle, state: &AppState, mode: AppMode) {
    state.reset_for_navigation();
    state.navigation.set_mode(mode.clone());
    let background_url = webview_service::build_webview_url(
        "background-webview",
        &state.navigation.get_background_uuid(),
        &mode,
    );
    let rendered_url = webview_service::build_webview_url(
        "rendered-webview",
        &state.navigation.get_rendered_uuid(),
        &mode,
    );
    handlers::navigate_webview(app, config::BACKGROUND_WEBVIEW_LABEL, &background_url);
    handlers::navigate_webview(app, config::RENDERED_WEBVIEW_LABEL, &rendered_url);
}
```

The UUIDs never change, so each webview stays on its own origin across modes. Session data that must survive a navigation of Rendered, such as `_passbolt_data`, is kept in `sessionStorage` by the Rendered `IPCHandler`.

### The two-step switch to workspace

Going to the workspace moves the Background first, and Rendered only when Background has booted:

1. `redirect_to_workspace()` resets the state, sets `Workspace` and navigates only Background. Rendered keeps showing the auth screen.
2. The workspace Background sends `passbolt.background.is-ready`.
3. `handle_background_ready()` calls `auth_service::deliver_cached_passphrase()`, which takes the passphrase from `AuthState`, sends it to Background as `passbolt.background.store-passphrase`, and calls `navigate_rendered()`, which navigates Rendered to `index-workspace.html` in a spawned task.

This avoids showing an empty workspace while Background loads, and it lets Background receive the passphrase before any request needs it. See [Account lifecycle](account-lifecycle.md).

### Reload

`passbolt.tab.reload` comes from the retry button of the unexpected error screen. `handle_reload()` cannot reload the current URL, because React Router paths like `/app/passwords` are not real files, so it navigates both webviews to `index-MODE.html` of the current mode.

## Related

- [Startup sequence](startup-sequence.md)
- [Webview lifecycle and navigation](webview-lifecycle.md)
- [Account lifecycle](account-lifecycle.md)
- [Webviews](../webviews/README.md)
