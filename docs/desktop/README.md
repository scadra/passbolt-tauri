---
title: passbolt-desktop
sidebar_position: 1
---

# passbolt-desktop

Understand why the code of this repository is now the code of **passbolt-desktop**, the version
the team runs, and how the security fixes of the old `master` were laid on top of it.

The Tauri app first grew on `master`: a port of the Windows app, reviewed and hardened page by
page while these docs were written. In parallel, the team kept its own working copy,
passbolt-desktop, and used it every day. That copy went further: it runs end to end, it has a
system tray with a quick access popup, and it solved problems `master` still had. It is now the
reference, and `master`'s fixes are kept only where passbolt-desktop did not already solve the
same problem.

```mermaid
flowchart LR
  M["old master: the port, the docs, the D0 security fixes"] --> F{"each fix"}
  D["passbolt-desktop: the working app, tray, WebView2 hardening"] --> B["this branch"]
  F -- "desktop has the same gap" --> K["kept on top"]
  F -- "desktop already solves it" --> R["reverted in favour of desktop"]
  K --> B
```

## Why passbolt-desktop is the reference

| Reason | What it means in the code |
|---|---|
| It works end to end | Import, sign in with or without MFA, the workspace, logout and session expiry are the flows the team uses daily on this code. |
| It has a third webview | The tray quick access popup (`tray-popup`) runs `ExtQuickAccess` of `passbolt-styleguide`, with its own IPC channels and buffer. See [What came from passbolt-desktop](what-came-from-desktop.md). |
| It hardens WebView2 | `webview_security::apply_windows_settings` turns off the WebView2 features the Windows app turned off, and a few more; on `master` that function only logged. |
| It fixed double delivery | One Rust listener per channel (`ipc_listener_service::register_listeners`), registered once in `main.rs`. Per-webview listeners ran a handler once per window, and the sign-in controller posted its second stage twice (HTTP 409). |
| Its boot sequence works as it is | The auth to workspace navigation relies on `_passbolt_data` mirrored in `sessionStorage` by both webviews. `master` had added a second path for the account data; passbolt-desktop does not need it, see [Reverted in favour of desktop](reverted-in-favour-of-desktop.md). |
| It survives Windows minimize | Closing the main window hides it, and on Windows minimizing hides it too (`handle_rendered_window_event`), so the OS does not suspend the process and the alarms of Background keep running. |
| It stopped an MFA loop | Entering the auth mode clears the in-memory cookie jar (`navigation_service::navigate_both_webviews`): echoing the rotated `passbolt_mfa` cookie made the server refuse every request. |
| It is tested and checked | 294 Rust tests (216 on `master`), 31 Jest test files (22 on `master`), a GitLab pipeline (`.gitlab-ci.yml`) and a pre-push hook (`.husky/pre-push`). |

## How the branch was built

1. The code of passbolt-desktop was brought in, one area per commit: CI, notes, build, the Tauri
   features, state, topics, tray, services, IPC, webviews, then both JavaScript apps.
2. Each security fix of `master` was cherry-picked on top, with its tests.
3. A fix whose problem passbolt-desktop already solves differently was reverted, so the working
   flow of passbolt-desktop stays as it is.
4. Two fixes were written for this branch: the account-not-found report wired alone, and the tray
   listener kept out of the logs.

The history exists in two shapes:

| Branch | Shape |
|---|---|
| `backup/passbolt-desktop-83-commits` | 83 coarse commits, one per area, with readable bodies. Read this one to understand the port. |
| `feat/passbolt-desktop` | The same tree split into 443 small commits (`git log master..HEAD`). |

Both end on the same tree: `git diff backup/passbolt-desktop-83-commits feat/passbolt-desktop`
is empty.

## Pages

| Page | What it covers |
|---|---|
| [What came from passbolt-desktop](what-came-from-desktop.md) | Every feature brought from passbolt-desktop, with its files. |
| [Fixes kept on top](fixes-kept-on-top.md) | Each security fix of the old `master` kept on this branch: what, why, where, and what behaves differently. |
| [Reverted in favour of desktop](reverted-in-favour-of-desktop.md) | The five fixes of `master` that were reverted, and how passbolt-desktop solves the same problem. |

## Related

- [Roadmap](../roadmap/README.md): what is done on this branch, and what is next.
- [From the Windows app](../windows/README.md): the comparison with the previous Windows app.
- [Security](../security/README.md)
