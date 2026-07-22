---
title: Clipboard, downloads and assets
sidebar_position: 8
---

# Clipboard, downloads and assets

This page documents three small services that do for the webviews what a browser would: write the clipboard (`clipboard_service`), save a file (`download_service`) and fetch an embedded asset (`asset_service`).

## clipboard_service

`src-tauri/src/services/clipboard_service.rs` writes text to the OS clipboard with the `arboard` crate (default features off).

```rust
pub fn write_to_clipboard(text: &str) -> Result<(), String>
```

| Error | Cause |
|---|---|
| `Failed to open clipboard: ...` | `arboard::Clipboard::new()` failed. |
| `Failed to write to clipboard: ...` | `set_text` failed. |

### Topics

`handle_clipboard` in `src-tauri/src/services/topics/background_handlers.rs` handles two topics from Background:

| Topic | Constant |
|---|---|
| `passbolt.clipboard.copy` | `config::BACKGROUND_CLIPBOARD` |
| `passbolt.background.clipboard-set-text` | `config::BACKGROUND_CLIPBOARD_SET_TEXT` |

The payload is a `ClipboardRequest`, a plain string or an object with `text`, optionally in a one-element array:

```json
["my-secret-password"]
```

```json
{ "text": "my-secret-password" }
```

A missing payload, an unparsable one or an empty text is logged and ignored. On success only the length is logged (`Clipboard updated (N chars)`). No IPC answer is sent.

A secret copied this way goes from Background to Rust to the OS clipboard: it never passes through the Rendered webview.

:::note
`passbolt.clipboard.copy-temporarily` and `passbolt.clipboard.cancel-content-flush` are declared in `ClipboardTopics` but have no Rust handler: they are forwarded to Background like any other topic.
:::
