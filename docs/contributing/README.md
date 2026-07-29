---
title: Contributing
sidebar_position: 1
---

# Contributing

Change Passbolt Desktop safely: the workflow, the conventions, the tests, the dependencies and
how to write these pages.

The repository holds three projects that you build and test separately: the Rust core in
`src-tauri/`, the hidden worker in `apps/background-webview/` and the visible UI in
`apps/rendered-webview/`. A change often touches more than one of them: a new IPC topic, for
instance, is a constant in Rust and a listener in a webview.
