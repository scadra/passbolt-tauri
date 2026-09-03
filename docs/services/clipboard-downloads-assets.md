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

`handle_clipboard` in `src-tauri/src/services/topics/background_handlers.rs` hands two topics from Background to `clipboard_service::write_from_ipc(ipc)`, which parses the payload and calls `write_to_clipboard`:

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

## download_service

`src-tauri/src/services/download_service.rs` saves a file to the user's Downloads folder without a dialog, like the former Windows `DownloadService`.

```rust
pub fn download(content: &str, filename: &str)
```

| Parameter | Description |
|---|---|
| `content` | A data URL, `data:MIME;base64,BASE64`. Everything after the first comma is decoded; without a comma the whole string is decoded. |
| `filename` | The suggested name, for example `passbolt-export-2026-04-22.csv`. |

Steps:

1. Decode the base64 with `base64::engine::general_purpose::STANDARD`.
2. Find the folder with `dirs::download_dir()`.
3. Sanitise the name with `sanitize_filename`.
4. Pick a free path with `unique_path`.
5. Write with `std::fs::write`.

Every failure (decode, no Downloads folder, write) is a warning log; the function returns nothing and no answer is sent to the webview.

### sanitize_filename

Keeps only the last path component (`Path::file_name`, which handles `/` and `\`), removes any remaining `..`, and falls back to `download` when the result is empty or `.`.

| Input | Output |
|---|---|
| `passbolt-export.csv` | `passbolt-export.csv` |
| `../../../etc/passwd` | `passwd` |
| `/etc/passwd` | `passwd` |
| `..` | `download` |
| empty | `download` |

### unique_path

Appends ` (1)` to ` (99)` before the extension when the file exists: `export.csv`, `export (1).csv`, `export (2).csv`. After 99 collisions it returns the original path, which is then overwritten.

### Topic

`passbolt.background.download-file` (`config::BACKGROUND_DOWNLOAD_FILE`), a reserved topic Rendered and the tray popup may not send. `handle_download_file` calls `download_service::download_from_ipc(ipc)`, which unwraps the payload, parses a `DownloadRequest` (`filename` defaults to `download`) and calls `download`. A missing or invalid payload is a warning.

```json
{ "filename": "passbolt-export.kdbx", "content": "data:application/octet-stream;base64,A9mimmf7S7UAAAMAAh..." }
```

## asset_service

`src-tauri/src/services/asset_service.rs` serves embedded Rendered files over IPC, because WKWebView blocks `fetch()` on the `passbolt://` scheme. The Rendered fetch polyfill uses it, for example for locale JSON files.

```rust
pub fn resolve_asset(asset_path: &str) -> FetchResponse
```

| Parameter | Description |
|---|---|
| `asset_path` | A path relative to `apps/rendered-webview/dist`, for example `locales/en-UK/common.json`. |

Behaviour:

- `is_safe_path` rejects an empty path, a path containing `..` and an absolute path (leading `/`): the answer is `FetchResponse::not_found()`.
- `resolve_rendered_asset` looks the path up in `RenderedDistAssets`, then retries `locales/X` as `locales/passbolt-X`.
- The MIME type comes from `protocol_service::mime_type_for_path`.
- Text types (`text/*`, `application/json`, `application/javascript`) are returned as UTF-8 with `encoding: "utf8"`; invalid UTF-8 falls back to base64. Every other type is base64 with `encoding: "base64"`.

### Topic

`passbolt.rendered.asset-fetch` (`config::RENDERED_ASSET_FETCH`) from Rendered or the tray popup. `handle_asset_fetch` requires a `requestId` and answers with `IpcMessage::success`, whatever the status, on the channel of the webview that asked (`handlers::forward_to_origin`):

```json
{
  "topic": "<REQUEST_ID>",
  "status": "SUCCESS",
  "requestId": "<REQUEST_ID>",
  "withMultipleParam": false,
  "message": {
    "status": 200,
    "headers": { "content-type": "application/json" },
    "body": "{\"hello\":\"Hello\"}",
    "encoding": "utf8"
  }
}
```

A missing file gives `status: 404`, body `Not found`, `content-type: text/plain`, `encoding: "utf8"`.

## Tests

| Location | Tests |
|---|---|
| `src-tauri/tests/services/download_service.rs` | 7 tests on `sanitize_filename`: normal name, Unix traversal, relative traversal, `..` only, empty string, absolute path, extension kept. |
| `clipboard_service`, `asset_service` | No dedicated test. |

## Related

- [Models](models.md): `ClipboardRequest`, `DownloadRequest`, `FetchResponse`.
- [Protocol and local folder](protocol-and-local-folder.md): the embedded asset folders.
- [Webviews](../webviews/README.md): the polyfills that send these topics.
- [Security](../security/README.md): why secrets avoid the Rendered webview.
