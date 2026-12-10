---
title: passbolt-sdk work
sidebar_position: 4
---

# passbolt-sdk work

See what `passbolt-sdk` must gain for the Rust worker, and what stays in the desktop app.

**Status: planned.** None of it blocks the start: `passbolt-core` builds on the published SDK
(`switch-case-passbolt-sdk` 0.1.11, `default-features = false` for rPGP only), and each gap has a
workaround in the app.

## What the SDK already covers

Login (GPGAuth), v4 and v5 resources, secrets, sharing, folders, groups with re-encryption, tags,
comments, metadata, CSV import and export. It also exposes two extension points the worker relies
on:

| Trait | Use in the worker |
|---|---|
| `HttpClient` | `BrokerHttpClient` sends every request through the Tauri process, with its cookie jar and the `csrfToken`. |
| `Engine` | The OpenPGP engine: rPGP, picked explicitly by `passbolt_core::openpgp()`. |
