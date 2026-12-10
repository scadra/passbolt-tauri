---
title: IPC and topics compared
sidebar_position: 7
---

# IPC and topics compared

Compare the message passing of the Windows app and of Passbolt Desktop: transport, envelope, routing, whitelist, and the exact difference between their topic lists.

The Windows lists come from `passbolt/Models/Messaging/AllowedTopics.cs` and `passbolt/Models/Messaging/Topics/*.cs` in `passbolt-windows`; the Tauri lists from `src-tauri/src/config.rs` and `src-tauri/src/topics/*.rs`. The diff below was made by extracting every string constant on both sides.

## Transport

| | Previous Windows app | Tauri | Verdict and why |
|---|---|---|---|
| JS to native | `window.chrome.webview.postMessage(JSON.stringify(ipc))` | `emit('rendered-ipc-message' or 'background-ipc-message', ipc)` from `@tauri-apps/api/event`, through the isolation iframe | **Changed**: the only portable channel in Tauri. |
| Native to JS | `CoreWebView2.PostWebMessageAsJson` | `app.emit_to(label, 'rendered-ipc-forward' or 'background-ipc-forward', ipc)` | **Changed**. |
| Who sent it | The `CoreWebView2` raising `WebMessageReceived`, checked against its virtual host | The event name, with a listener per window (`ipc_listener_service`) | **Regressed (to confirm)**: Tauri events carry no sender. See [Security](../security/README.md). |
| Off on foreign hosts | `IsWebMessageEnabled = IsVirtualHost(uri)` on every navigation | Capabilities bound to the window labels, no `remote` URLs | **Changed**: equivalent intent, different mechanism. |
| Delivery to a loading page | Posted at once | Buffered until `*_page_loaded` (Rendered) or dropped with a warning (Background) | **Trade-off**: avoids WKWebView deadlocks, but a message to a loading Background is lost. |
| Concurrency | No limit | One request at a time per webview, others queued, 1 s slot timer (`IPCHandler.js`) | **Trade-off**: ordering is predictable; throughput is lower. |

## Envelope

| Field | Windows `IPC.cs` | Tauri `IpcMessage` (`models/ipc_message.rs`) |
|---|---|---|
| `topic` | `string`, `[Required]` | `String` |
| `status` | `string` | `Option<String>`, omitted when `None` |
| `message` | `object` | `Option<serde_json::Value>` |
| `requestId` | `string` | `Option<String>`; responses also carry it |
| `withMultipleParam` | `bool` | `bool`, kept for compatibility; the Tauri JS sends arguments as a JSON array instead |

Windows sanitized every incoming JSON with `SerializationHelper.SanitizeData` (removes `<script>` blocks and the word `require`). Tauri parses with `serde_json` and validates by type: **Changed**, the regex stripping could alter legitimate data (a secret containing `require`).
