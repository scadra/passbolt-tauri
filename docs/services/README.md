---
title: Rust services
sidebar_position: 1
---

# Rust services

This section is a module-by-module reference of the Rust backend in `src-tauri/src/`: what each service does, its public functions, the topics that trigger it, the state it touches and its tests.

The IPC routing itself (listeners, topic whitelist, request IDs, buffering) is described in [IPC](../ipc/README.md). The threat model and the reasons behind each check are in [Security](../security/README.md).
