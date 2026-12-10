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
