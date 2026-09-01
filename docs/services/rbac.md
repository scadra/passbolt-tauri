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

## How the response is intercepted

```mermaid
sequenceDiagram
    participant RV as Rendered or tray popup
    participant R as Rust
    participant BG as Background
    RV->>R: passbolt.rbacs.find-me with requestId
    R->>R: ipc.add_request_id and ipc.add_pending_request
    R->>BG: forward
    BG->>R: response, topic = requestId
    R->>R: ipc.claim_response gives original_topic find-me
    R->>R: rbac_service::inject_desktop_denies
    R->>RV: forward the modified response to its origin
```

1. `RenderedTopicService::handle` registers the `requestId` as an awaited response with its `WebviewOrigin`, like every request. The tray popup goes through the same path.
2. `rendered_handlers::handle_rbac_request` also calls `state.ipc.add_pending_request(request_id, "passbolt.rbacs.find-me")`, then forwards to Background.
3. When Background answers, `background_handlers::handle_response_forward` calls `state.ipc.claim_response(topic)`. If the returned `ClaimedResponse::original_topic` is `passbolt.rbacs.find-me`, it calls `inject_desktop_denies(&mut ipc.message)` before forwarding the response to `ClaimedResponse::origin`.

## inject_desktop_denies

```rust
pub fn inject_desktop_denies(message: &mut Option<Value>)
```

When `message` is a JSON array, for each action in `DESKTOP_DENY_ACTIONS`, the private `add_or_update`:

- finds the entry whose `ui_action.name` equals the action, and sets its `control_function` to `"Deny"`;
- otherwise appends a new `RbacEntry::new(action, "Deny")`.

Anything else (`None`, an object) is left untouched.

A created entry has random UUIDs for every ID, because no such row exists on the server:

```json
{
  "id": "<UUID>",
  "foreign_id": "<UUID>",
  "role_id": "<UUID>",
  "control_function": "Deny",
  "foreign_model": "UiAction",
  "action": { "id": "<UUID>", "name": "Mobile.transfer" },
  "ui_action": { "id": "<UUID>", "name": "Mobile.transfer" }
}
```

:::note
This only hides UI. It is not an authorization boundary: the server still enforces its own RBAC.
:::

## Tests

| Test file | Tests |
|---|---|
| `src-tauri/tests/services/rendered_topic.rs` | `rbac_request_registers_pending_request_for_interception`, `rbac_intercept_lifecycle`. |
| `src-tauri/tests/services/background_topic.rs` | `response_forward_with_rbac_interception`. |

These tests check the `IpcState` bookkeeping; `inject_desktop_denies` itself has no direct test.

## Related

- [Models](models.md): `RbacEntry` and `RbacAction`.
- [Application state](state.md): `IpcState::claim_response` and pending requests.
- [IPC](../ipc/README.md): request and response correlation.
