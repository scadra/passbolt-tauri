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
