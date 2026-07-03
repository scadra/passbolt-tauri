---
title: Release builds
sidebar_position: 7
---

# Release builds

Build an optimized binary and the platform installers with `tauri build`.

## Prerequisites

- The toolchain of [Prerequisites](prerequisites.md) on the platform you target: Tauri builds the
  installers of the OS it runs on. There is no cross-compilation setup in the repository.
- Network access: the build runs `npm install` in both webviews.
