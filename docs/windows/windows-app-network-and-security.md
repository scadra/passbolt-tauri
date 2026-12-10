---
title: Windows app network, storage and security
sidebar_position: 4
---

# Windows app network, storage and security

See how the Windows app reaches the Passbolt server, keeps its data and secrets, and protects its two WebView2 controls, down to the packaging and the tests.

## HTTP: intercept and proxy

The webviews of the Windows app make real HTTP requests; C# intercepts all of them. `MainController.LoadWebviews` calls `AddWebResourceRequestedFilter("*", CoreWebView2WebResourceContext.All)` on both controls and subscribes `WebResourceRequested`.

```mermaid
flowchart TD
  Req["Request from a webview"] --> Allowed{"HttpService.IsResourceAllowed: context, origin, webview"}
  Allowed -- no --> Block["BlockRequest: 403 Forbidden"]
  Allowed -- yes --> Xhr{"Context is XmlHttpRequest?"}
  Xhr -- no --> Pass["Served by WebView2: virtual host or network"]
  Xhr -- yes --> Opt{"Method OPTIONS?"}
  Opt -- yes --> Pre["ResolveOptionMethod: 200 + CORS headers"]
  Opt -- no --> Srv{"isCallToServer: same origin as trusted domain?"}
  Srv -- yes --> Proxy["BuildHttpRequest, HttpClient.SendAsync, SendResponseToWebview"]
  Srv -- no --> Direct["Reaches its origin directly: locales, pwnedpasswords, Duo, amplitude"]
```

### The per-context filter

`HttpService.IsResourceAllowed(uri, context, isRendered)` allows, per `CoreWebView2WebResourceContext`:

| Context | Background | Rendered |
|---|---|---|
| `XmlHttpRequest` | Own virtual host, `background.dist`, trusted domain, `https://api.pwnedpasswords.com` | Own virtual host, `rendered.dist`, trusted domain, pwnedpasswords, Duo host and `https://api2.amplitude.com/2/httpapi` during a Duo MFA |
| `Script` | Own virtual host, `background.dist` | Same, plus trusted domain and Duo |
| `Stylesheet`, `Image` | Refused | Own host, `rendered.dist`, trusted domain, Duo |
| `Font` | Refused | Own host, `rendered.dist`, trusted domain |
| `Media`, `Websocket` | Refused | Refused |
| Other (`Document`...) | Left to the navigation guard | Left to the navigation guard |

Origins are compared with `UriBuilderHelper.IsSameOrigin` (scheme, host case-insensitive, port).

### The proxy

For an allowed `XmlHttpRequest` to the trusted domain, `HttpService`:

1. `BuildHttpRequest`: copies method, URI, body stream and headers (`Content-Type` goes to the content headers).
2. Sends it with an `HttpClient` whose handler has `AllowAutoRedirect = false`: redirects are returned to the webview, never followed.
3. `SendResponseToWebview`: adds `Access-Control-Allow-Origin` (the webview's origin), `Access-Control-Allow-Credentials: true`, `Access-Control-Allow-Methods` and `Access-Control-Allow-Headers`, copies every response header, extracts the `Set-Cookie` lines into `CookiesManager`, and returns a `CoreWebView2WebResourceResponse` with the body as a stream (binary bodies are kept).
4. On an `HttpRequestException` (TLS error, unreachable host), `SendErrorToWebview` answers `400` with `{"header": {"message": ...}, "body": ...}` so that the extension's `toJson()` works.

`OPTIONS` requests never reach the server: the API does not support them, so `ResolveOptionMethod` answers `200` with the CORS headers.

The trusted domain is set from `account-metadata.domain` at launch or when Background starts the auth app, and unset when Background goes back to import.

### Cookies

`CookiesManager` keeps a `Dictionary<string, string>`. `addCookie` accepts a `Set-Cookie` line only if it matches a strict regex of the expected attributes, then keeps `name=value`. Background reads a value with `passbolt.background.get-cookie`, which `cookiePolyfill.js` sends for `chrome.cookies.get`. Because the synthesized response also carries the server's `Set-Cookie` headers, WebView2 receives them too.

## Content Security Policy

`LocalFolderService` writes the CSP as a `meta` tag in each generated page. All pages share `default-src 'none'; form-action 'none'; base-uri 'none';`.

| Page | Directives added |
|---|---|
| Rendered, all modes | `script-src https://rendered.dist/Rendered/; style-src https://rendered.dist/Rendered/dist/themes/; style-src-attr 'unsafe-inline'; font-src https://rendered.dist/Rendered/fonts/;` |
| Rendered import | `img-src https://rendered.dist/Rendered/img/;` |
| Rendered auth | `img-src https://rendered.dist/Rendered/img/ DOMAIN/; connect-src https://rendered.dist/Rendered/dist/locales/;` |
| Rendered workspace | `img-src https://rendered.dist/Rendered/img/ DOMAIN/ data: blob: ; connect-src https://rendered.dist/Rendered/dist/locales/;` |
| Background, all modes | `script-src https://background.dist/Background/;` |
| Background import | `connect-src https://background.dist/Background/dist/locales/;` |
| Background auth | `connect-src https://background.dist/Background/dist/locales/ DOMAIN/;` |
| Background workspace | `connect-src https://background.dist/Background/dist/locales/ DOMAIN/ https://api.pwnedpasswords.com;` |

`DOMAIN/` is the account domain with a trailing slash (`getCspAllowedUrlOnTrustedDomain`). Rendered has no `connect-src` to the server: it cannot call the API.

## Navigation guards

| Webview | Allowed URLs (`canNavigate`) |
|---|---|
| Background | `https://HOST/Background/(index-import.html or index-auth.html or index-workspace.html)` only |
| Rendered | The three `https://HOST/Rendered/index-*.html` pages, and on its own host the routes `/app/passwords`, `/app/passwords/view/UUID`, `/app/folders/view/UUID`, `/app/groups/view/UUID` or `/edit/UUID`, `/app/users`, `/app/users/view/UUID`, `/app/settings/(mfa or profile or passphrase or keys or security-token or theme or account-recovery)` |
| Rendered during MFA | Plus the `MfaService.InitMfaUrls(domain)` regexes, with the domain escaped: `DOMAIN/mfa/verify/(duo or totp or yubikey)?redirect=/`, `DOMAIN/mfa/verify/duo(/prompt or /callback)` with any query, the Duo host `^https://api-[a-fA-F0-9]{8,16}\.duosecurity\.com(/.*)?$`, and `DOMAIN/` (completion) |

`MainController.AllowNavigation` cancels anything else; a cancelled navigation ending with `/auth/login` triggers a logout. When Rendered reaches a Duo URL, `MfaService.SetDuoUrl` records its origin, which then opens the Duo and amplitude rows of the resource filter. `RenderedFrameNavigationStarting` and `BackgroundFrameNavigationStarting` exist to guard iframe navigations but are not subscribed to any event.

### New windows and external links

`NewWindowRequested` is always marked handled, so no window ever opens. For Rendered, `RenderedNavigationService.CanOpenBrowser` launches the default browser for URLs starting with `https://help.passbolt.com/` or `https://www.passbolt.com/`, or equal to `https://en.wikipedia.org/wiki/Phishing`. `RenderedTopic.CanOpenToBrowser` also opens `https://help.passbolt.com/` URLs sent as a message payload.

## WebView2 settings

`MainController.SetWebviewSettings`, applied to both controls on their first `about:blank` navigation:

| Setting | Value | Effect |
|---|---|---|
| `AreDevToolsEnabled` | `false` | No devtools, even in debug |
| `IsSwipeNavigationEnabled` | `false` | No back/forward swipe |
| `IsPasswordAutosaveEnabled` | `false` | Edge does not offer to save passwords |
| `AreHostObjectsAllowed` | `false` | No C# object exposed to JavaScript |
| `AreDefaultScriptDialogsEnabled` | `false` | No `alert`, `confirm`, `prompt` |
| `AreDefaultContextMenusEnabled` | `false` | No browser context menu |
| `AreBrowserAcceleratorKeysEnabled` | `false` | No F12, Ctrl+R, Ctrl+P... |
| `NewWindowRequested` | handler | No new window |
| `IsWebMessageEnabled` | per navigation | Off while on a foreign host |

## Storage

The webviews use the browser's own `localStorage`, persisted on disk in the WebView2 profile of the app:

- Background: `passbolt/Webviews/Background/src/polyfill/storagePolyfill.js` maps `chrome.storage.local.get`, `set`, `remove` and `clear` to `localStorage`, and posts `passbolt.background.localstorage-update`, `-delete` or `-clear` on each write.
- Rendered: `RenderedWebview.js` writes the copy to its own `localStorage` on `passbolt.rendered.localstorage-*` and dispatches a `StorageEvent`; `src/shared/WebviewStorage.js` reads `localStorage`.
- The profile is wiped with `CoreWebView2.Profile.ClearBrowsingDataAsync()` only when the import app starts.

## Credentials: the Credential Locker

`CredentialLockerService` uses `Windows.Security.Credentials.PasswordVault`. Each entry is a `PasswordCredential(resource, userName, password)`:

| Resource | Password (JSON) | Model |
|---|---|---|
| `account-metadata` | `domain`, `user_id`, `username`, `first_name`, `last_name`, `security_token` (`code`, `color`, `textcolor`), `server_public_armored_key`, `user_public_armored_key`, `theme`, `locale` | `Models/CredentialLocker/AccountMetaData.cs` |
| `account-secret` | `user_id`, `user_private_armored_key` | `AccountSecret.cs` |
| `configuration` | `renderedUrl`, `backgroundUrl` | `ApplicationConfiguration.cs` |

The user name is the Windows account: `LocalUserManager.GetCurrentUser()` asks `Windows.System.User.FindAllAsync()` for the locally authenticated local user and takes its `AccountName`, else `DisplayName`, else first and last name. This is why the manifest declares the `userAccountInformation` capability.

## Native side effects

| Feature | Implementation |
|---|---|
| Clipboard | `passbolt.background.clipboard-set-text`: `Clipboard.SetContentWithOptions` with `IsAllowedInHistory = false` and `IsRoamable = false`, so the secret stays out of Windows clipboard history and cloud sync. |
| Downloads | `passbolt.background.download-file`: `DownloadService` decodes the data URL and writes through the UWP `DownloadsFolder.CreateFileAsync(filename, CreationCollisionOption.GenerateUniqueName)`. |
| External links | `Windows.System.Launcher.LaunchUriAsync`. |
| Crash | `App_UnhandledException` shows the message and stack trace in a dialog and exits. |
| Logging | `Debug.WriteLine` and `Console.WriteLine` only; no log file. |
| Localization | `passbolt/Strings/*/Resources.resw` in 14 locales, for package strings such as `AppDisplayName`. The UI strings come from the styleguide. |

## Packaging and release

- MSIX bundle (`AppxBundle` `Always`, `AppxBundlePlatforms` `x86|x64|arm|arm64`), identity `Passbolt.Passbolt`, capabilities `internetClient`, `userAccountInformation`, `privateNetworkClientServer`.
- Distributed through the Microsoft Store (product `9PFXS2WVKVPB`). Debug packages are attached to GitHub releases with a `.cer` to trust manually.
- `.github/workflows/release.yaml` and `release_candidate.yaml` only create the GitHub release from `RELEASE_NOTES.md`; the build is done in Visual Studio with the UWP workload.
- Requires a Passbolt API 4.2.0 or later (`README.md`).

## Tests

| Suite | Where | Size |
|---|---|---|
| C# | `passbolt-windows-tests/` (MSTest, a UWP test app with its own `Package.appxmanifest`) | 83 `[TestMethod]` in 20 files: `MainPageController`, the four navigation services, `HttpService`, `MfaService`, `DownloadService`, the Credential Locker models, `AllowedTopics`, `IPC`, and the `Utils` helpers |
| JavaScript | `passbolt/Webviews/*/src/**/*.test.js` (Jest) | 27 test files |

## Related

- [The Windows app](windows-app-architecture.md)
- [Security model compared](security-compared.md)
- [Storage, credentials and network compared](storage-credentials-network-compared.md)
