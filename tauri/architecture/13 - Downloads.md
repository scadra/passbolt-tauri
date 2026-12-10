# Downloads

In a browser, `<a download>` or `URL.createObjectURL` triggers the browser's native save dialog. A Tauri webview has no download manager and does not intercept these events. Downloads are handled entirely in Rust: the JS side converts content to a Data URL, sends it over IPC, and Rust writes the file directly to the OS Downloads folder.

Source: `src-tauri/src/services/download_service.rs`

---

## Why not the browser mechanism

The Rendered and Background webviews are sandboxed with strict CSP and no `<a>` download affordance wired to the OS. The browser extension code uses `worker.port.emit(DOWNLOAD_FILE, ...)` — a pattern that maps to the `chrome.downloads` API in a real extension. In the desktop app, that emit is caught by Rust instead.

---

## IPC topic

```
passbolt.background.download-file
```

Defined in `src-tauri/src/config.rs`. Only Background can emit it — the Rendered webview has no path to trigger downloads directly.

**Payload:**

```rust
pub struct DownloadRequest {
    pub filename: String,   // e.g. "export.csv", "private.asc"
    pub content: String,    // Data URL: "data:{mime};base64,{base64}"
}
```

Content is always a Data URL. JS controllers build it with:

```javascript
const blob = new Blob([content], { type: mimeType });
const dataUrl = await FileService.blobToDataURL(blob);
worker.port.emit(DOWNLOAD_FILE, { content: dataUrl, filename });
```

---

## Rust handler

`BackgroundTopicService` routes the topic to `download_service::download_from_ipc()`:

```
background-ipc-message {topic: passbolt.background.download-file}
    ↓
BackgroundTopicService → handle_download_file()
    ↓
download_service::download_from_ipc()
    → deserialize DownloadRequest
    → download(content, filename)
```

`download()` does four things in sequence:

**1. Parse the Data URL**

```rust
let base64_data = content.split_once(',').map(|(_, data)| data).unwrap_or(content);
```

The MIME type prefix is discarded — the file extension already encodes the type.

**2. Decode base64**

```rust
let bytes = base64::engine::general_purpose::STANDARD.decode(base64_data)?;
```

**3. Resolve the destination**

```rust
let downloads_dir = dirs::download_dir();  // ~/Downloads on all three platforms
let safe_name = sanitize_filename(filename);
let path = unique_path(&downloads_dir, &safe_name);
```

**4. Write to disk**

```rust
std::fs::write(&path, &bytes)?;
```

No dialog, no confirmation. The file appears in the Downloads folder.

---

## Filename sanitization

`sanitize_filename()` extracts only the final path component and strips `..`:

```rust
fn sanitize_filename(raw: &str) -> String {
    Path::new(raw)
        .file_name()                     // drops any directory prefix
        .and_then(|name| name.to_str())
        .unwrap_or("download")
        .to_string()
}
```

A payload of `"../../etc/passwd"` becomes `"passwd"`, written to `~/Downloads/passwd`. The file cannot escape the Downloads directory.

---

## Collision handling

If a file with the same name already exists, a counter suffix is appended — matching the convention most OS file managers use:

```
export.csv → export (1).csv → export (2).csv → …
```

The loop runs up to 99 attempts. Beyond that it falls back to the original path (overwrite). In practice, 99 collisions on the same filename never occur.

---

## Platform support

No platform-specific code. The `dirs` crate resolves the Downloads directory on all three targets:

| Platform | Path |
|---|---|
| macOS | `~/Downloads` |
| Windows | `%USERPROFILE%\Downloads` |
| Linux | `~/Downloads` (XDG) |

`std::fs::write` and the base64 decoder are cross-platform by construction.

---

## Fire-and-forget semantics

Rust does not send a response back to Background after writing the file. The download is considered a side effect, not a request/response operation. Errors are logged at `warn` level but not surfaced to the JS caller. This matches the extension model where `chrome.downloads.download()` returns immediately and failure is reported via a separate event (which the desktop app does not implement).

---

## Keyboard shortcut block

The Rendered webview's `browserSecurityPolyfill.js` intercepts `Cmd+J` (macOS) and `Ctrl+J` (Windows/Linux) and calls `preventDefault()`. These shortcuts open the browser download manager in a standard webview. Since no download manager exists, the shortcut is silently swallowed to avoid an empty or broken UI state.
