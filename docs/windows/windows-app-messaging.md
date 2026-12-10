---
title: Windows app messaging
sidebar_position: 3
---

# Windows app messaging

See how the two WebView2 controls of the Windows app talk through C#: the transport, the envelope, the topic whitelist, the routing classes, request IDs, buffering and the RBAC rewrite.

## Transport: WebView2 web messages

| Direction | JavaScript | C# |
|---|---|---|
| Webview to C# | `window.chrome.webview.postMessage(JSON.stringify(ipc))` in `IPCHandler.emit` | `CoreWebView2.WebMessageReceived` on both controls, handled by `MainController.WebMessageReceived` with `e.TryGetWebMessageAsString()` |
| C# to webview | `window.chrome.webview.addEventListener("message", ...)` in `IPCHandler.initListener` | `CoreWebView2.PostWebMessageAsJson(SerializationHelper.SerializeToJson(ipc))` |

Both webviews post to the same C# handler. `MainController` tells them apart by the sender's current URL: `backgroundNavigationService.canNavigate(webviewSender.Source)` routes to `BackgroundTopic.ProceedMessage`, `renderedNavigationService.canNavigate(...)` to `RenderedTopic.ProceedMessage`.

The JavaScript side is `src/shared/IPCHandler.js` in each of `passbolt/Webviews/Background` and `passbolt/Webviews/Rendered`. It offers `on`, `once`, `emit` and `request`, the same API the extension's port offers, so the extension code runs unchanged.

## The envelope

`passbolt/Models/Messaging/IPC.cs`:

| Field | Type | Meaning |
|---|---|---|
| `topic` | `string`, `[Required]`, `[AllowedTopic]` | A topic name, or a `requestId` when the message is a response. |
| `status` | `string` | `SUCCESS` or `ERROR` on a response, otherwise `null`. |
| `message` | `object` | The payload. With several arguments, a JSON string of the array. |
| `requestId` | `string` | A UUID on requests. The C# constructors `IPC(topic)` and `IPC(topic, message)` generate one with `Guid.NewGuid()`. |
| `withMultipleParam` | `bool` | Set by `IPCHandler.request` when there is more than one argument; the Rendered handler then `JSON.parse`s `message` into arguments. |

```json
{"topic": "passbolt.resources.update", "requestId": "0b1f2c4e-8f7a-4c1d-9a3e-5d6f7a8b9c0d", "message": "[{...}, null]", "withMultipleParam": true}
```

A response reuses the request ID as its topic:

```json
{"topic": "0b1f2c4e-8f7a-4c1d-9a3e-5d6f7a8b9c0d", "status": "SUCCESS", "message": {...}}
```

`SerializationHelper.DeserializeFromJson` deserializes with `TypeNameHandling.None` and first runs `SanitizeData`, which strips `<script...</script>` and the word `require` (not `required`) from the raw JSON.

## Checks in `MainController.WebMessageReceived`

In order, a message is dropped when:

1. The message is not a string or the sender cannot be resolved (`GetCoreWebView2Sender`).
2. The sender is not on its own virtual host (`IsVirtualHost` on either navigation service). An external MFA page in Rendered therefore cannot post.
3. `requestId` is present and does not match `^[0-9a-f]{8}-[0-9a-f]{4}-[0-5][0-9a-f]{3}-[089ab][0-9a-f]{3}-[0-9a-f]{12}$`.
4. `topic` is empty or `AllowedTopics.IsTopicNameAllowed(topic)` is false.

Besides, `MainController.AllowNavigation` sets `CoreWebView2.Settings.IsWebMessageEnabled` to `navigationService.IsVirtualHost(uri)` on every navigation: the web message channel is switched off while a webview is on a foreign host.

## The whitelist: `AllowedTopics.cs`

`passbolt/Models/Messaging/AllowedTopics.cs` is a static class:

- 15 constants for the native topics: `ERROR`, `BACKGROUND_READY`, `BACKGROUND_IMPORT`, `BACKGROUND_AFTER_LOGOUT`, `BACKGROUND_DOWNLOAD_FILE`, `BACKGROUND_STORE_PASSPHRASE`, `BACKGROUND_SET_THEME`, `BACKGROUND_SET_SECURITY_TOKEN`, `BACKGROUND_SET_LOCALE`, `BACKGROUND_AUTHENTICATION_ERROR`, `RENDERED_READY`, `BACKGROUND_GET_COOKIE`, `BACKGROUND_ROTATE_KEY`, `RENDERED_RELOAD`, `BACKGROUND_CLIPBOARD_SET_TEXT`. All but `BACKGROUND_IMPORT` are put in the `topics` list.
- `InitTopics()` adds the string constants of 34 classes in `passbolt/Models/Messaging/Topics/*.cs`, read by reflection with `ListHelper.GetClassContantsToList(type)`.
- `requestIds`, a `List<string>` of request IDs that may come back as topics, and `pendingRequests`, a `Dictionary<string, string>` from request ID to the original topic.

| Method | Use |
|---|---|
| `IsTopicNameAllowed(topic)` | `topics.Contains(topic) \|\| requestIds.Contains(topic)` |
| `AddRequestId(id)`, `proceedRequestId(id)` | Register a request ID; remove it and return whether it was there (one-shot). |
| `AddPendingRequest`, `GetPendingRequest`, `HasPendingRequest`, `RemovePendingRequest` | Response interception. |

All these lists are static and shared by both webviews. There is no expiry.

## Routing messages from Background

`BackgroundTopic.ProceedMessage(ipc)` (`passbolt/Models/Messaging/Webviews/BackgroundTopic.cs`) reads `account-metadata` from the Credential Locker on every message, then switches on the topic:

| Topic | Action |
|---|---|
| `passbolt.background.is-ready` | With a `pendingRequestId` (import), answers it `SUCCESS` to Rendered. Otherwise sets Background ready; if both are ready, sends `passbolt.background.is-ready` to Rendered and `passbolt.rendered.is-ready` to Background; if a passphrase is held, sends `passbolt.background.store-passphrase` and navigates Rendered to the workspace. |
| `passbolt.background.get-cookie` | Reads `CookiesManager.getCookie(name)` and answers Background with `topic` set to the request ID. |
| `passbolt.background.set-theme`, `set-locale`, `set-security-token` | Updates `account-metadata` in the Credential Locker. |
| `passbolt.background.rotate-private-key` | Replaces `userPrivateArmoredKey` in `account-secret`. No check of the key. |
| `passbolt.auth.redirect-to-mfa` | MFA navigation, see [The Windows app](windows-app-architecture.md). |
| `passbolt.background.save-account` | Saves the account, switches Background to auth. |
| `passbolt.background.authentication-error` | Rolls the import back. |
| `passbolt.background.download-file` | `DownloadService.Download`. |
| `passbolt.background.localstorage-update`, `-delete`, `-clear` | Re-sent to Rendered as `passbolt.rendered.localstorage-*`. |
| `passbolt.auth.logout` | Back to auth mode. |
| `passbolt.auth.after-login` | Keeps the passphrase, `RedirectToWorkspace()`. |
| `passbolt.passphrase.request`, the four `passbolt.progress.*` topics, `passbolt.auth.after-logout` | Registers the request ID if any, forwards to Rendered as is. |
| `passbolt.background.clipboard-set-text` | Writes to the Windows clipboard with `ClipboardContentOptions` `IsAllowedInHistory = false` and `IsRoamable = false`. |
| Anything else | Must be a registered request ID (`proceedRequestId`); if a pending request is attached to it, `mapResponse` rewrites it; then forwarded to Rendered. |

Note that `passbolt.clipboard.copy` has no case in `BackgroundTopic`: it is a known topic, but it reaches the default branch and is dropped unless it is a request ID.

## Routing messages from Rendered

`RenderedTopic` (`passbolt/Models/Messaging/Webviews/RenderedTopic.cs`) builds its own list from 32 topic classes (all of them except `LocalStorageTopics` and `ProgressTopics`; `PermissionTopics` and `UserTopics` are added twice), plus `RENDERED_READY` and `RENDERED_RELOAD`. `ProceedMessage`:

1. Drops the message if the topic is neither in that list nor a registered request ID. It builds an `UnauthorizedTopicException` but does not throw it.
2. `passbolt.rendered.is-ready`: sets Rendered ready and runs the bilateral handshake. `MainController` has already drained Background's pending messages (`ProcessPendingMessages`).
3. A string `message` starting with `https://help.passbolt.com/` opens in the default browser (`Windows.System.Launcher.LaunchUriAsync`).
4. Any listed topic: `AllowedTopics.AddRequestId(ipc.requestId)`.
5. `passbolt.rbacs.find-me`: `AddPendingRequest(requestId, FIND_ME)` so that the response can be rewritten.
6. `passbolt.tab.reload`: reloads both webviews and stops.
7. Otherwise: `PostWebMessageAsJson` to Background, unchanged.

Rendered can send any topic of the topic classes, including `passbolt.background.save-account`, `passbolt.auth.after-login` or `passbolt.auth.redirect-to-mfa`. These are forwarded to Background, not handled by C#, so Rendered cannot make C# save an account; but Background receives them as if they were legitimate.

## Request IDs and responses

```mermaid
sequenceDiagram
  participant RV as Rendered
  participant CS as C# MainController
  participant BG as Background
  RV->>CS: topic passbolt.resources.update, requestId R
  CS->>CS: RenderedTopic: AddRequestId R
  CS->>BG: same message
  BG->>CS: topic R, status SUCCESS
  CS->>CS: IsTopicNameAllowed R, BackgroundTopic default: proceedRequestId R
  CS->>RV: topic R, status SUCCESS
```

The same list serves both directions: a request ID registered by Background (a passphrase prompt) can be answered by Rendered, and one registered by Rendered can be answered by Background.

## Buffering while Rendered boots

`WebviewOrchestratorService` holds `Rendered` and `Background` booleans, both `true` at start. `MainController` sets Rendered to `false` on every Rendered navigation other than the MFA URLs, and on every non-`about:blank` Background navigation.

`BackgroundTopic.canProceedMessage(ipc)` adds the message to `pendingMessages` when Rendered is not ready, but always returns `true`. The message is therefore forwarded at once **and** replayed when Rendered says it is ready.

## RBAC rewrite

When Background answers a `passbolt.rbacs.find-me` request, `BackgroundTopic.mapResponse` deserializes the array of `RbacEntity` and `RbacService.AddDesktopRbac` sets `control_function` to `Deny` for seven UI actions, adding them when missing:

| UI action | Hides |
|---|---|
| `Administration.viewWorkspace` | The administration workspace |
| `Duo.configuration` | Duo MFA setup |
| `Passkeys.configuration` | Passkey setup |
| `Avatar.upload` | Avatar upload |
| `Mobile.transfer` | Transfer to the mobile app |
| `Desktop.transfer` | Transfer to another desktop |
| `Profil.accountRecovery` | Account recovery in the profile |

## Related

- [The Windows app](windows-app-architecture.md)
- [IPC and topics compared](ipc-and-topics-compared.md)
- [IPC of Passbolt Desktop](../ipc/README.md)
