---
title: Models
sidebar_position: 12
---

# Models

This page lists every struct and enum in `src-tauri/src/models/`, with its fields, serde names and a JSON example.

| Module | Types | Direction |
|---|---|---|
| `ipc_message` | `IpcMessage`, `unwrap_ipc_array` | Both ways |
| `messaging` | `AllowedTopics` | Internal |
| `account_metadata` | `AccountMetadata`, `SecurityToken` | Keyring, Background |
| `account_secret` | `AccountSecret` | Keyring, Background |
| `mfa_request` | `MfaRequest` | From Background |
| `http_fetch_request` | `HttpFetchRequest` | From Background |
| `fetch_response` | `FetchResponse` | To Background and Rendered |
| `clipboard_request` | `ClipboardRequest` | From Background |
| `download_request` | `DownloadRequest` | From Background |
| `rbac_entry` | `RbacEntry`, `RbacAction` | To Rendered |
