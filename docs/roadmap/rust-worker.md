---
title: Rust worker
sidebar_position: 2
---

# Rust worker

Replace the hidden Background webview, which runs the browser extension and OpenPGP.js, with a
sandboxed Rust process built on `passbolt-sdk` and rPGP.

**Status: in progress.** The `feat/rust-worker` branch adds the first crate, `passbolt-core`, and
measures rPGP on the metadata of a large vault.
