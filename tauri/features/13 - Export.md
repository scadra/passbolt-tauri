# Export

Resource export runs in Workspace mode. Background fetches, decrypts, and formats the selected resources into a file, then hands the result to Rust for writing to disk. No save dialog is shown — the file goes directly to `~/Downloads`.

Source: `apps/background-webview/src/services/exportResourcesFilesService.js`, `src-tauri/src/services/download_service.rs`

---

## Flow

```mermaid
sequenceDiagram
    participant RV as Rendered
    participant BG as Background
    participant RS as Rust

    RV->>RS: passbolt.export-resources.export-to-file {resourceIds, format}
    RS->>BG: forward
    BG->>BG: fetch resources from API
    BG->>BG: decrypt secrets (passphrase from Config)
    BG->>BG: format file (CSV / JSON / KDBX)
    BG->>BG: encode as Data URL (base64)
    BG->>RS: passbolt.background.download-file {content, filename}
    RS->>RS: decode base64, write to ~/Downloads
```

---

## Steps

**1. Rendered requests export**

`passbolt.export-resources.export-to-file` carries the list of resource IDs and the target format. Rust forwards it to Background unchanged.

**2. Background prepares content**

`ExportResourcesFileService.download()` orchestrates:
- Fetches the selected resources from the API
- Decrypts each secret using the passphrase held in `Config` (no user prompt)
- Formats the data according to the requested format
- Encodes the result as a Data URL: `data:{mime};base64,{base64}`

**3. Background triggers download**

Background emits `passbolt.background.download-file` with the Data URL and filename. This is a fire-and-forget emit — no response is expected.

**4. Rust writes to disk**

`download_service` decodes the base64, sanitizes the filename, resolves `~/Downloads`, and calls `std::fs::write()`. See [[13 - Downloads]] for the full mechanism.

---

## Formats

| Format | File extension | MIME type |
|---|---|---|
| CSV | `.csv` | `text/csv` |
| JSON | `.json` | `text/plain` |
| KeePass | `.kdbx` | `application/x-keepass` |

Filename pattern: `passbolt-export-YYYY-MM-DD.{ext}`

---

## Progress

Background sends progress notifications to Rendered throughout the operation (fetch → decrypt → format → done). These are forwarded by Rust via the standard buffer-or-forward mechanism and displayed as a progress bar in the UI.

---

## Topics

| Topic | Direction | Purpose |
|---|---|---|
| `passbolt.export-resources.export-to-file` | Rendered → Background | Initiate export |
| `passbolt.export-policies.get` | Rendered → Background | Get allowed export formats |
| `passbolt.background.download-file` | Background → Rust | Deliver encoded file for disk write |
