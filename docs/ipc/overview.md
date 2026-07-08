---
title: Traffic overview
sidebar_position: 2
---

# Traffic overview

This page shows how a message travels between the two webviews and Rust, with the four event names and one full round trip.

## The three parties

| Party | Label | Role on the wire |
|---|---|---|
| Rendered | `rendered-webview` | The visible React UI. Sends requests, receives responses, storage updates and prompts. |
| Background | `background-webview` | The hidden worker running `passbolt-browser-extension`. Answers requests, calls the API through Rust, sends storage updates. |
| Rust | the Tauri process | Receives every message, validates it, handles some topics itself, and forwards the rest to the other webview. |

The two webviews never talk to each other directly. Every message goes through Rust.
