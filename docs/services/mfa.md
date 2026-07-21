---
title: MFA
sidebar_position: 3
---

# MFA

This page documents `mfa_service` and how the multi-factor verification flow runs across `auth_service`, `cookie_service` and `navigation_service`.

The desktop app does not render MFA forms itself: it navigates the Rendered webview to the Passbolt server's own `/mfa/verify/...` page, then detects the redirect that ends the verification.
