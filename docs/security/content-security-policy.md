---
title: Content Security Policy
sidebar_position: 4
---

# Content Security Policy

Read the exact Content Security Policy each webview gets in each mode, and why each directive is there.

## Where the CSP comes from

Tauri's own CSP injection is off (`"csp": null` in `tauri.conf.json`). `ProtocolService::handle_webview_request` builds the policy for every `index-import.html`, `index-auth.html` and `index-workspace.html` request with `local_folder_service::generate_csp` and sends it twice:

| Channel | Why |
|---|---|
| `Content-Security-Policy` HTTP response header | Authoritative, applies before any byte of the document is parsed. |
| `<meta http-equiv="Content-Security-Policy">` in the generated HTML | Same value, a second copy inside the document. |

The index response also carries `Cache-Control: no-cache, no-store, must-revalidate`, so a mode change always gets a fresh policy. The policy is generated per request from `AppState`: the webview's UUID, the mode and the trusted domain at that moment.
