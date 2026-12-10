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
