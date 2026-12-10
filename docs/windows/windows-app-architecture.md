---
title: The Windows app
sidebar_position: 2
---

# The Windows app

See how the Passbolt Windows app, the starting point of Passbolt Desktop, is built: its runtime, its two WebView2 controls, their origins, the index pages it writes and the way it moves between modes.

All paths on this page are relative to the `passbolt-windows` repository. The C# project is in `passbolt/`, the JavaScript apps in `passbolt/Webviews/`, the tests in `passbolt-windows-tests/`.

## Runtime and stack

| Item | Value | Where |
|---|---|---|
| App model | UWP (Universal Windows Platform), `TargetPlatformIdentifier` `UAP` | `passbolt/passbolt-windows.csproj` |
| Target | Windows 10 `10.0.19041.0`, minimum `10.0.17763.0` | `passbolt-windows.csproj` |
| UI | XAML, one `Page` (`MainPage`) holding two `WebView2` controls from `Microsoft.UI.Xaml` 2.8.7 (WinUI 2) | `passbolt/MainPage.xaml` |
| Web engine | Microsoft Edge WebView2 (Chromium) | `Microsoft.Web.WebView2.Core` |
| Language | C# on `Microsoft.NETCore.UniversalWindowsPlatform` 6.2.14 | `passbolt-windows.csproj` |
| JSON | `Newtonsoft.Json` 13.0.4 | `passbolt/Utils/SerializationHelper.cs` |
| HTTP | `System.Net.Http.HttpClient` | `passbolt/Services/HttpService/HttpService.cs` |
| Secrets | `Windows.Security.Credentials.PasswordVault` (the Credential Locker) | `passbolt/Services/CredentialLockerService/CredentialLockerService.cs` |
| Package | MSIX bundle `Passbolt.Passbolt`, version `2.16.0.0`, platforms `x86`, `x64`, `arm`, `arm64` | `passbolt/Package.appxmanifest` |

:::note
Some comments in the Tauri code call the Windows app "WinUI 3". It is a UWP app that uses the WinUI 2 `WebView2` control (`Microsoft.UI.Xaml` 2.8.7), not a WinUI 3 / Windows App SDK app.
:::

## Components

```mermaid
flowchart TB
  App["App.xaml.cs: OnLaunched"]
  Page["MainPage.xaml: Rendered + Background WebView2"]
  MC["Controllers/MainController.cs"]
  subgraph Services
    LFS["LocalFolderService: index pages + CSP"]
    WS["Rendered/BackgroundWebviewService: virtual hosts"]
    NS["Rendered/BackgroundNavigationService: URL allow lists"]
    HS["HttpService: resource filter + proxy"]
    CLS["CredentialLockerService: PasswordVault"]
    MFA["MfaService: MFA and Duo URLs"]
    RB["RbacService: desktop Deny rules"]
    DL["DownloadService"]
    ORC["WebviewOrchestratorService: ready flags"]
  end
  subgraph Messaging["Models/Messaging"]
    AT["AllowedTopics.cs + Topics/*.cs"]
    BT["Webviews/BackgroundTopic.cs"]
    RT["Webviews/RenderedTopic.cs"]
  end
  CM["Models/Cookies/CookiesManager.cs"]
  App --> Page --> MC
  MC --> LFS
  MC --> WS
  MC --> NS
  MC --> HS
  MC --> CLS
  MC --> BT
  MC --> RT
  BT --> AT
  RT --> AT
  HS --> CM
  BT --> CM
  BT --> RB
  BT --> DL
  MC --> MFA
  MC --> ORC
```

| Class | File | Role |
|---|---|---|
| `App` | `passbolt/App.xaml.cs` | Entry point. `OnLaunched` calls `LocalFolderService.Instance.InitiateLocalFolder()` and navigates the root `Frame` to `MainPage`. `App_UnhandledException` shows a **Critical Error** `ContentDialog` with the message and stack trace, then exits. |
| `MainPage` | `passbolt/MainPage.xaml`, `MainPage.xaml.cs` | Declares `Rendered` (visible) and `Background` (`Visibility="Collapsed"`) `WebView2` controls, both on `about:blank`, and hands their navigation events to `MainController`. |
| `MainController` | `passbolt/Controllers/MainController.cs` | The orchestrator: loads the webviews, applies the settings, guards navigation, filters and proxies HTTP, receives web messages and dispatches them. |
| `WebviewService`, `RenderedWebviewService`, `BackgroundWebviewService` | `passbolt/Services/WebviewService/` | Create the virtual host mappings and the per-install host names. |
| `WebviewOrchestratorService` | `passbolt/Services/WebviewService/WebviewOrchestratorService.cs` | Singleton holding two booleans, `Rendered` and `Background` ready. |
| `AbstractNavigationService`, `RenderedNavigationService`, `BackgroundNavigationService` | `passbolt/Services/NavigationService/` | Regex allow lists of URLs per webview, `IsVirtualHost`, the external link list. |
| `LocalFolderService` | `passbolt/Services/LocalFolder/LocalFolderService.cs` | Writes the `index-*.html` files with their CSP into the app's local folder. |
| `HttpService` | `passbolt/Services/HttpService/HttpService.cs` | Per-context resource filter, proxy of the server calls, CORS headers, cookie capture. |
| `CookiesManager` | `passbolt/Models/Cookies/CookiesManager.cs` | In-memory `name` to `value` dictionary filled from `Set-Cookie`. |
| `CredentialLockerService` | `passbolt/Services/CredentialLockerService/CredentialLockerService.cs` | `PasswordVault` CRUD for `account-metadata`, `account-secret` and `configuration`. |
| `MfaService` | `passbolt/Services/MfaService/MfaService.cs` | MFA URL regexes, Duo host capture, completion check. |
| `RbacService` | `passbolt/Services/RbacService/RbacService.cs` | Adds `Deny` controls to the `passbolt.rbacs.find-me` response. |
| `DownloadService` | `passbolt/Services/DownloadService/DownloadService.cs` | Decodes a data URL and writes it to the Downloads folder. |
| `BackgroundTopic`, `RenderedTopic` | `passbolt/Models/Messaging/Webviews/` | Route messages from each webview; see [Windows app messaging](windows-app-messaging.md). |

`LocalStorageService` (`passbolt/Services/LocalStorage/LocalStorageService.cs`) and the models `PassboltData` and `PassboltConfig` (`passbolt/Models/LocalStorage/`) are present but not referenced by the running code.

## Origins and virtual hosts

WebView2 has no custom scheme in this app. Each webview gets **virtual host mappings** (`CoreWebView2.SetVirtualHostNameToFolderMapping`): an `https://` host name that WebView2 serves from a local folder.

| Host | Folder | Access kind | Serves |
|---|---|---|---|
| `UUID.passbolt.local` (import) or `UUID.SERVER-HOST` (after an account exists) | `ApplicationData.Current.LocalFolder\Webviews` | `DenyCors` | The generated `index-*.html` under `/Rendered/` or `/Background/` |
| `rendered.dist` | The installed `Webviews` folder (`Package.Current.InstalledLocation`) | `Allow` | Rendered scripts, themes, fonts, images, locales |
| `background.dist` | The installed `Webviews` folder | `Allow` | Background scripts and locales |

The host names come from `WebviewService.GetApplicationConfiguration()`:

- With no account, each call generates `Guid.NewGuid() + ".passbolt.local"` for each webview. Nothing is stored.
- With an account and no saved configuration, it generates `GUID.SERVER-HOST` (the host of `account-metadata.domain`, for example `3f2c....passbolt.example.com`) for each webview and saves both in the Credential Locker as `configuration` (`ApplicationConfiguration` with `renderedUrl` and `backgroundUrl`). The origins are then stable across launches.

So a signed-in Background loads `https://GUID.passbolt.example.com/Background/index-auth.html` and its script from `https://background.dist/Background/dist/background-auth.js`.

## Index pages written to disk

`LocalFolderService.InitiateLocalFolder()` recreates `LocalFolder\Webviews\Rendered` and `LocalFolder\Webviews\Background` at each launch (`CreationCollisionOption.ReplaceExisting`). `CreateRenderedIndex(name, script, stylesheet, trustedDomain)` and `CreateBackgroundIndex(name, script, trustedDomain)` then write the page of the current mode:

```html title="LocalFolder/Webviews/Background/index-auth.html"
<!DOCTYPE html> <html> <head>  <meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; form-action 'none'; base-uri 'none'; script-src https://background.dist/Background/; connect-src https://background.dist/Background/dist/locales/ https://passbolt.example.com/;" />
<body> <script src="https://background.dist/Background/dist/background-auth.js"></script> </body></html>
```

The Rendered page also loads `https://rendered.dist/Rendered/src/js/stylesheet.js` with `data-file` set to `ext_authentication.min.css` or `ext_app.min.css`. The CSP of each mode is detailed in [Windows app network, storage and security](windows-app-network-and-security.md).

On each mode change, `BackgroundTopic` deletes the previous index files (`LocalFolderService.RemoveFile`) and writes the new ones.

## Modes

The same three modes as in Passbolt Desktop, each with a bundle pair built by the webpack configs of `passbolt/Webviews/*/webpack.config.js`:

| Mode | Files | Bundles | When |
|---|---|---|---|
| Import | `index-import.html` | `rendered-import.js`, `background-import.js` | No `account-metadata` in the Credential Locker |
| Auth | `index-auth.html` | `rendered-auth.js`, `background-auth.js` | An account exists, user not signed in |
| Workspace | `index-workspace.html` | `rendered-workspace.js`, `background-workspace.js` | After sign-in (and MFA) |

## Startup sequence

```mermaid
sequenceDiagram
  participant App as App.OnLaunched
  participant LFS as LocalFolderService
  participant MC as MainController
  participant CL as CredentialLocker
  participant BG as Background WebView2
  participant RV as Rendered WebView2
  App->>LFS: InitiateLocalFolder
  App->>MC: new MainPage, new MainController
  BG->>MC: NavigationStarting about:blank
  MC->>CL: GetAccountMetadata
  alt account exists
    MC->>MC: httpService.setTrustedDomain
    MC->>LFS: CreateRenderedIndex and CreateBackgroundIndex auth
  else no account
    MC->>LFS: CreateRenderedIndex and CreateBackgroundIndex import
  end
  MC->>MC: LoadWebviews: EnsureCoreWebView2Async, SetVirtualHost x2
  opt import
    MC->>BG: Profile.ClearBrowsingDataAsync
  end
  MC->>BG: Source = https://HOST/Background/index-MODE.html
  MC->>RV: Source = https://HOST/Rendered/index-MODE.html
  MC->>MC: AddWebResourceRequestedFilter star, subscribe WebMessageReceived
  MC->>BG: SetWebviewSettings
  BG->>MC: NavigationCompleted auth
  MC->>BG: passbolt.account.set-current with AccountKit
  BG->>MC: passbolt.background.is-ready
  RV->>MC: passbolt.rendered.is-ready
  MC->>RV: passbolt.background.is-ready
  MC->>BG: passbolt.rendered.is-ready
```

Details worth knowing:

- `MainController.BackgroundNavigationStarting` is the real start: the `about:blank` navigation of the hidden control triggers `LoadWebviews()`.
- `BackgroundNavigationCompleted` sends `passbolt.account.set-current` with an `AccountKit` (`accountMetaData` plus `accountSecret`) whenever Background lands on `index-auth.html`, or on `index-workspace.html` right after `index-import.html`. It is sent by `Messaging.Send`, which registers its `requestId`.
- A new `RenderedTopic` is created after every successful Background navigation.

## Mode transitions

| Trigger | Handler | What happens |
|---|---|---|
| `passbolt.background.save-account` (import done) | `BackgroundTopic`, `AuthImportTopics.SAVE_ACCOUNT` | Keeps the `requestId` as `pendingRequestId`, `CreateAccount` in the Credential Locker, `SetVirtualHost()` again (new host based on the server domain, saved as `configuration`), writes `index-auth.html` for Background only and navigates Background to it. On the next `passbolt.background.is-ready`, `proceedPendingRequest()` answers `SUCCESS` to Rendered. |
| `passbolt.background.authentication-error` during import | `BackgroundTopic` | Removes `account-metadata` and `account-secret`, rewrites `index-import.html`, sends Background back to import. |
| `passbolt.auth.after-login` | `BackgroundTopic` | Keeps the passphrase in a field, `RedirectToWorkspace()`: deletes the current index files, writes the workspace ones, navigates Background. On `passbolt.background.is-ready` it sends `passbolt.background.store-passphrase` to Background, navigates Rendered to `/Rendered/index-workspace.html` and sets the field to `null`. |
| `passbolt.auth.redirect-to-mfa` | `BackgroundTopic`, `AuthenticationTopics.REQUIRE_MFA` | Keeps the passphrase, adds the MFA URLs to Rendered's allow list, navigates Rendered to `DOMAIN/mfa/verify/PROVIDER?redirect=/`. When Rendered starts navigating to `DOMAIN/`, `MainController` cancels it, removes the MFA URLs and calls `RedirectToWorkspace()`. |
| `passbolt.auth.logout` | `BackgroundTopic`, `AuthenticationTopics.LOG_OUT` | Deletes the workspace index files, writes the auth ones, navigates both webviews. |
| Navigation to `.../auth/login` (session expired) | `MainController.AllowNavigation` | Cancels the navigation and replays `passbolt.auth.logout`. |
| `passbolt.tab.reload` from Rendered | `RenderedTopic` | `Reload()` on both webviews. |

## There is no tray icon

The Windows app has no system tray icon, no minimize-to-tray and no `NotifyIcon`: a search of the C# sources, the XAML and the manifest finds none. The app is a single window; closing it ends the session. The Tauri app has no tray either.

## Related

- [Windows app messaging](windows-app-messaging.md)
- [Windows app network, storage and security](windows-app-network-and-security.md)
- [Side-by-side comparison](architecture-comparison.md)
- [Architecture of Passbolt Desktop](../architecture/README.md)
