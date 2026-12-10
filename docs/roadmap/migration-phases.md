---
title: Migration phases
sidebar_position: 3
---

# Migration phases

Follow the move from the Background webview to the Rust worker, phase by phase, with a way back
for each topic until the end.

The migration never stops the app. A routing table sends each topic either to the webview or to
the worker, so topics move one by one and can move back. Both backends share the session, because
the cookie jar and the CSRF token already live in the Tauri process.

| Phase | Goal | Status |
|---|---|---|
| [0. Spikes](#phase-0-spikes) | Prove rPGP, the broker and the sandbox before committing. | In progress |
| [1. Foundations](#phase-1-foundations) | Workspace, `BackgroundBackend`, worker launch, IPC recorder. No functional change. | In progress |
| [2. Import and auth](#phase-2-import-and-auth) | The first two modes on the worker. | Planned |
| [3. Workspace, read](#phase-3-workspace-read) | Lists, details, secrets, permissions, RBAC. | Planned |
| [4. Workspace, write](#phase-4-workspace-write) | Create, edit, share, move, groups. | Planned |
| [5. Account and admin](#phase-5-account-and-admin) | Users, keys, MFA settings, policies, import and export. | Planned |
| [6. Switch over](#phase-6-switch-over) | Every topic on the worker, then remove the webview. | Planned |
| [7. Worker sandbox](#phase-7-worker-sandbox) | OS sandbox, memory locking, watchdog. In parallel from phase 1. | Planned |
