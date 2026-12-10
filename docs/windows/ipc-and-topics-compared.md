---
title: IPC and topics compared
sidebar_position: 7
---

# IPC and topics compared

Compare the message passing of the Windows app and of Passbolt Desktop: transport, envelope, routing, whitelist, and the exact difference between their topic lists.

The Windows lists come from `passbolt/Models/Messaging/AllowedTopics.cs` and `passbolt/Models/Messaging/Topics/*.cs` in `passbolt-windows`; the Tauri lists from `src-tauri/src/config.rs` and `src-tauri/src/topics/*.rs`. The diff below was made by extracting every string constant on both sides.
