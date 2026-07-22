---
title: RBAC
sidebar_position: 9
---

# RBAC

This page documents `rbac_service`, which hides from the UI the features the desktop app does not support by rewriting the user's RBAC list on its way to Rendered.

## Why

The Rendered webview runs the same React UI as the browser extension. The UI shows or hides features according to the RBAC entries returned by `passbolt.rbacs.find-me`. Some features cannot work on desktop, so Rust forces them to `Deny` whatever the server says. The list is the one of the former WinUI 3 `RbacService.AddDesktopRbac`.

## The denied actions

`DESKTOP_DENY_ACTIONS` in `src-tauri/src/services/rbac_service.rs`:

| UI action | What it hides |
|---|---|
| `Administration.viewWorkspace` | The administration workspace. |
| `Duo.configuration` | Duo MFA configuration. |
| `Avatar.upload` | Avatar upload. |
| `Mobile.transfer` | Account transfer to the mobile app. |
| `Desktop.transfer` | Account transfer to a desktop app. |
| `Profil.accountRecovery` | Account recovery in the user profile. |
