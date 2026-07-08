---
title: Error handling and logging
sidebar_position: 11
---

# Error handling and logging

This page explains how the Rust core reports errors, how they reach the webviews, and how to read the logs.

## The AppError type

`src-tauri/src/error.rs` defines one error enum with `thiserror`:

```rust title="src-tauri/src/error.rs"
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Unauthorized topic: {0}")]
    UnauthorizedTopic(String),
    #[error("Invalid request ID: {0}")]
    InvalidRequestId(String),
    #[error("Credential error: {0}")]
    CredentialError(String),
    #[error("Webview not found: {0}")]
    WebviewNotFound(String),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Tauri error: {0}")]
    TauriError(#[from] tauri::Error),
}
```

Only `keyring_service.rs` uses it today, with `CredentialError`, for every keyring read, write and delete failure, and for "No account to update". The other variants are declared but not built anywhere.
