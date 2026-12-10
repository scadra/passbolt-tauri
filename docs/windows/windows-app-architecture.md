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
