---
title: Authentication and account
sidebar_position: 2
---

# Authentication and account

This page documents `auth_service` and `account_service`, the two services that move the app between the import, auth and workspace modes.

`src-tauri/src/services/auth_service.rs` orchestrates the sign-in lifecycle: it caches the passphrase, hands the account to Background, and navigates the webviews. `src-tauri/src/services/account_service.rs` persists an imported account and rolls it back when its first sign-in fails.
