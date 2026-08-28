---
title: Rendered webview
sidebar_position: 8
---

# Rendered webview

This page describes the visible webview: its three React apps, how they mount `passbolt-styleguide` components with a port and a storage, and how they wait for Background before showing anything. The same npm project also builds the tray popup, described in [Tray popup webview](tray-webview.md).

## Layout of `apps/rendered-webview`

| Path | Content |
|---|---|
| `index-import.js`, `index-auth.js`, `index-workspace.js` | Entry points, one per mode. |
| `index-tray.js` | Entry point of the tray popup. See [Tray popup webview](tray-webview.md). |
| `src/AppImport.js`, `src/AppAuthentication.js`, `src/AppWorkspace.js` | The root components. |
| `src/components/RenderedWebview.js` | Wrapper of every app: listens to the storage topics. |
| `src/components/OrchestrateLoginBoxMain.js` | The desktop version of the login box state machine. |
| `src/contexts/ResourcesWebviewContext.js` | Opens the password list when the resources arrive. |
| `src/shared/IPCHandler.js` | The port, plus `renderedStore`. See [JavaScript IPC client](ipc-client.md). |
| `src/shared/WebviewStorage.js` | The `storage` object given to the apps. See [Storage sync](storage-sync.md). |
| `src/shared/Logger.js` | `debug`, `info`, `warn`, `error` with a `[Rendered]` prefix, silent when `NODE_ENV` is `production`. See [Logger](#logger). |
| `src/topics/trayTopics.js` | JS copy of four constants of `src-tauri/src/topics/tray_topics.rs`. Not imported yet. |
| `src/polyfill/` | Browser, security, fetch, external link and drag and drop shims. See [Rendered polyfills](rendered-polyfills.md). |
| `src/js/Stylesheet.js` | Plain script, not bundled: picks the CSS theme. |
| `img/`, `fonts/` | Static images (`img/logo/icon-90.jpg`, `img/controls/infinite-bar.gif`) and a font. |
| `test/jest.setup.js`, `src/**/*.test.js` | Jest setup and tests. See [Testing](testing.md). |

## Entry points

Each entry point installs its polyfills, creates the port and the storage, and renders the root component into a new `div` appended to `body`. React 17's `ReactDOM.render` is used.

```js title="apps/rendered-webview/index-workspace.js"
import "./src/polyfill/browserPolyfill";
import "./src/polyfill/browserSecurityPolyfill";
import AppWorkspace from "./src/AppWorkspace";
import IPCHandler from "./src/shared/IPCHandler";
import React from "react";
import ReactDOM from "react-dom";
import WebviewStorage from "./src/shared/WebviewStorage";
import "./src/polyfill/dragAndDropPolyfill"
import "./src/polyfill/externalLinkPolyfill"
import { setFetchPolyfillPort } from "./src/polyfill/fetchPolyfill"

export async function main() {
    const channel = new IPCHandler();
    setFetchPolyfillPort(channel);
    const storage = new WebviewStorage().storage;
    const domContainer = document.createElement("div");
    document.body.appendChild(domContainer);
    ReactDOM.render(<AppWorkspace port={channel} storage={storage} />, domContainer);
}

main()
```

| Polyfill | Import | Auth | Workspace | Tray |
|---|---|---|---|---|
| `browserPolyfill` | Yes | Yes | Yes | Yes |
| `browserSecurityPolyfill` | Yes | Yes | Yes | Yes |
| `externalLinkPolyfill` | Yes | Yes | Yes | No |
| `fetchPolyfill` with `setFetchPolyfillPort` | No | Yes | Yes | No |
| `dragAndDropPolyfill` | No | No | Yes | No |

`port` and `storage` are the two props every styleguide app expects. In the browser extension they are a `chrome.runtime` port and `browser.storage`. Here they are `IPCHandler` and `WebviewStorage`, so the styleguide components run without change.

## Import mode: `AppImport`

`AppImport` renders the account kit import flow of the styleguide:

```text
RenderedWebview
└─ AppContext.Provider  value: port, storage, extensionVersion "2.0.1", siteSettings {url: ""}
   └─ TranslationProvider  loadingPath "/apps/rendered-webview/dist/locales/{{lng}}/{{ns}}.json"
      └─ Router
         ├─ LogoSVG
         ├─ Route "/"
         │  └─ ImportAccountKitContextProvider
         │     └─ OrchestrateAccountKitImportation
         └─ Footer
```

On mount it calls `port.request("passbolt.rendered.is-ready")`. `extensionVersion` comes from `apps/rendered-webview/package.json`.

`ImportAccountKitContextProvider` (from `passbolt-styleguide/src/react-extension/contexts/Desktop/`) drives the import with four requests: `passbolt.background.verify-account-kit`, `passbolt.auth-import.verify-passphrase`, `passbolt.auth-import.import-account`, then `passbolt.auth.login`. Their Background side is in [Background webview](background-webview.md).

## Auth mode: `AppAuthentication`

`AppAuthentication` shows the login form once Background is ready.

1. On mount, it listens to `passbolt.background.is-ready` and emits `passbolt.rendered.is-ready`.
2. Rust answers with `passbolt.background.is-ready` when both sides are ready (the bilateral handshake).
3. `handleBackgroundReady` removes the `#temporary-skeleton` element if any, then loads the state:

| State | Source |
|---|---|
| `userSettings` | `new UserSettings(_passbolt_data.config)` from `storage.local.get`. If the data is not there yet, it waits for the `storage` event of `_passbolt_data`. |
| `siteSettings` | `new SiteSettings(await port.request("passbolt.organization-settings.get"))` |
| `extensionVersion` | `port.request("passbolt.addon.get-version")` |
| `locale` | `port.request("passbolt.locale.get")`, `en-UK` by default |

The app renders only when all four are set (`isReady`). It also exposes `onUpdateLocaleRequested`, which reads the locale again.

```text
RenderedWebview
└─ AppContext.Provider  value: port, storage, userSettings, siteSettings, extensionVersion, locale
   └─ TranslationProvider  loadingPath "dist/locales/{{lng}}/{{ns}}.json"
      └─ Router
         └─ AuthenticationLoginContextProvider
            ├─ LogoSVG
            ├─ OrchestrateLoginBoxMain
            └─ Footer
```

`OrchestrateLoginBoxMain` is a reduced copy of the styleguide's login orchestrator. It maps the states of `AuthenticationLoginContext` to components:

| `AuthenticationLoginWorkflowStates` | Component |
|---|---|
| `SIGN_IN` | `Login` with `canRememberMe={false}`, `isSsoAvailable={false}`, `isDesktop={true}` |
| `ACCEPT_NEW_SERVER_KEY` | `AcceptLoginServerKeyChange` |
| `SIGNING_IN` | `LoadingSpinner` "Signing in, please wait..." |
| `SIGN_IN_ERROR` | `DisplayUnexpectedError` "Sorry, you have not been signed in." |
| `UNEXPECTED_ERROR` | `DisplayUnexpectedError` |
| `LOADING` | `LoadingSpinner` |

The main window shows no "remember me" and no SSO: `canRememberMe={false}` and `isSsoAvailable={false}`. Background now registers the extension's `RememberMeEvents` in auth mode and answers `passbolt.sso.get-local-configured-provider` with `null`, but only for the login screen of the tray popup, which asks for them. After a successful sign in, Rust navigates the webviews to the workspace, or Rendered to the server's MFA page.

## Workspace mode: `AppWorkspace`

`AppWorkspace` is the full password manager. It means to mount the application only once the account data is there:

```js title="apps/rendered-webview/src/AppWorkspace.js"
async isReady() {
  const storageData = await this.props.storage.local.get(["_passbolt_data"]);
  return storageData?._passbolt_data;
}

// in render(), inside <RenderedWebview>:
{this.isReady() && <ExtAppContextProvider port={this.props.port} storage={this.props.storage}>
```

`isReady()` is `async`, so `render()` gets a `Promise`, which is always truthy: the tree mounts at once, on the first render. It works because `ExtAppContextProvider` reads `_passbolt_data` through `WebviewStorage`, which falls back to `sessionStorage`, where the Rendered `IPCHandler` copied `_passbolt_data` in auth mode. Rendered keeps its origin across the navigation, so the copy is there. See [Storage sync](storage-sync.md#how-_passbolt_data-survives-navigation).

`AppWorkspace` does not send `passbolt.rendered.is-ready` itself: `RenderedWebview` does, on the first `resources` update (see below).

Once mounted, the tree is the extension's app, with a desktop subset of providers:

```text
RenderedWebview
└─ ExtAppContextProvider  port, storage
   └─ TranslationProvider  loadingPath "dist/locales/{{lng}}/{{ns}}.json"
      └─ RbacContextProvider
         └─ AccountRecoveryUserContextProvider  ExtAppAccountRecoveryUserService(port)
            └─ PasswordPoliciesContext
               └─ WorkflowContextProvider
                  └─ MfaContextProvider
                     └─ ActionFeedbackContextProvider
                        └─ ManagedClipboardServiceProvider
                           └─ DialogContextProvider
                              └─ AnnouncementContextProvider
                                 └─ ContextualMenuContextProvider
                                    └─ RoleContextProvider
                                       └─ LoadingContextProvider
                                          └─ ProgressContextProvider
                                             ├─ DisplayActionFeedbacks
                                             ├─ HandleFolderMoveStrategyEvents
                                             ├─ HandleProgressEvents
                                             ├─ HandleSessionExpired
                                             ├─ HandlePassphraseEntryEvents
                                             └─ Router
                                                └─ NavigationContextProvider
                                                   └─ Switch: the routes below
```

| Routes | Providers | Main component |
|---|---|---|
| `/app/folders/view/:filterByFolderId`, `/app/passwords/view/:selectedResourceId`, `/app/passwords` | `PasswordExpirySettingsContextProvider`, `ExportPoliciesSettingsContextProvider`, `ResourceWorkspaceContextProvider`, `MetadataTypesSettingsLocalStorageContextProvider`, `ResourceTypesLocalStorageContextProvider`, `SecretRevisionsSettingsContextProvider`, `ResourcePasswordGeneratorContextProvider`, `DragContextProvider`, `ResizableSidebarContextProvider` | `ResourcesWebviewContext` and `DisplayResourcesWorkspace` |
| `/app/groups/view/:selectedGroupId`, `/app/groups/edit/:selectedGroupId`, `/app/users/view/:selectedUserId`, `/app/users` | `UserWorkspaceContextProvider`, `DragContextProvider`, `ResizableSidebarContextProvider` | `DisplayUserWorkspace` |
| `/app/settings` | `UserSettingsContextProvider`, `UserPassphrasePoliciesContextProvider` | `DisplayUserSettingsWorkspace`, with `ManageAnnouncements` |
| `/` | none | `HandleRouteFallback` |

The password and user routes also mount `ManageDialogs`, `ManageWorkflows` and `ManageContextualMenu`; the settings route mounts `ManageDialogs`. There is no route for the administration workspace.

The `Handle*` components answer requests from Background. For example, `HandlePassphraseEntryEvents` shows the passphrase dialog when Background sends `passbolt.passphrase.request`, and its answer goes back with the request ID as topic. `HandleSessionExpired` shows the dialog when `passbolt.auth.after-logout` arrives.

### `ResourcesWebviewContext`

This invisible component watches the `storage` events. When `resources` changes while the resource workspace has no filter (`ResourceWorkspaceFilterTypes.NONE`), it navigates to `/app/passwords` with the `ALL` filter. In practice it opens the password list the first time the resources arrive from Background.

## `RenderedWebview`

Every app is wrapped in `RenderedWebview`, a `div` that registers three listeners on the port:

| Topic | Handler |
|---|---|
| `passbolt.rendered.localstorage-update` | Dispatches a `StorageEvent` with `key` and `newValue`. The first time `key` is `resources`, calls `port.request("passbolt.rendered.is-ready")`. |
| `passbolt.rendered.localstorage-clear` | Nothing: the IPC handler already cleared `renderedStore`. |
| `passbolt.rendered.localstorage-delete` | Nothing, for the same reason. |

## Themes with `Stylesheet.js`

The theme CSS is not bundled. Rust's generated HTML includes `src/js/Stylesheet.js` in the `head`, with the CSS file of the mode in `data-file`: `ext_authentication.min.css` for import and auth, `ext_app.min.css` for the workspace.

The tray popup gets the same script with `ext_quickaccess.min.css`.

The script:

1. Reads `_passbolt_data` from `sessionStorage` (React and `renderedStore` do not exist yet).
2. Uses `config["user.settings.theme"]` if it is one of `default`, `midgar`, `solarized_light`, `solarized_dark`. Otherwise `midgar` when the system prefers a dark scheme, `default` if not.
3. Creates or updates `link#stylesheet` with `href` set to `/apps/rendered-webview/dist/themes/THEME/FILE`.
4. Listens to `storage` events: when `_passbolt_data` carries another valid theme, it swaps the stylesheet. Changing the theme in the settings therefore applies at once.

The theme folders come from `passbolt-styleguide/build/css/themes`, copied by webpack. See [Bundling and embedding](bundling.md).

## Logger

`src/shared/Logger.js` is the logger the project rules ask for (`.claude/rules/use-logger-not-console.md`): `Logger.debug("[Area]", ...)`, `info`, `warn`, `error`, each printed through `console` with a `[Rendered]` prefix, and nothing when `process.env.NODE_ENV` is `production`.

No Rendered code imports it yet: `IPCHandler`, the apps and the polyfills still call `console.*`. The webpack config sets `mode: 'development'`, so `NODE_ENV` is `development` in every bundle and the logger would print in a release build too. See [Error handling and logging](../architecture/error-handling-and-logging.md#javascript).

## Desktop detection in the styleguide

`browserPolyfill.js` sets `window.chrome.webview = true`. The styleguide checks it in two places:

- `canUseService.canRoleUseAction`: the desktop RBAC rules decide first when defined. Rust adds its own denies to the `passbolt.rbacs.find-me` answer.
- `NavigationContext.onGoToUserSettingsDuoSetupRequested`: goes to the extension's MFA settings instead of the API page.

## Related

- [Rendered polyfills](rendered-polyfills.md): fetch, external links, drag and drop.
- [Tray popup webview](tray-webview.md): the other app built from this project.
- [Storage sync](storage-sync.md): where `renderedStore` gets its data.
- [Background webview](background-webview.md): the other side of each request.
- [Security](../security/README.md): the Rendered CSP and the navigation guard.
