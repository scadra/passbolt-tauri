---
title: Roadmap
sidebar_position: 1
---

# Roadmap

See where Passbolt Desktop is going: a background written entirely in Rust on `passbolt-sdk`, a
hardened security model, and a codebase ready to ship.

The code is now the code of [passbolt-desktop](../desktop/README.md), with the security fixes of
the old `master` on top. It runs three webviews: Rendered, the tray quick access popup, and the
hidden Background webview that runs the browser extension's code and OpenPGP.js. The main track of
the roadmap replaces Background with a Rust worker built on
[passbolt-sdk](https://github.com/scadra/passbolt-rust-sdk) and its rPGP engine; Rendered and the
tray popup stay. Every other track either prepares that move or stands on its own.

```mermaid
flowchart LR
  DK["passbolt-desktop port: done"] --> P0["Phase 0: spikes"]
  D0["D0 hardening kept on top: done"] --> P0
  P0 --> P1["Phase 1: foundations"]
  P1 --> P2["Phase 2: import and auth"]
  P2 --> P3["Phase 3: workspace, read"]
  P3 --> P4["Phase 4: workspace, write"]
  P4 --> P5["Phase 5: account and admin"]
  P5 --> P6["Phase 6: switch over, remove Background"]
  P1 -.-> P7["Phase 7: worker sandbox, in parallel"]
  SDK["passbolt-sdk work"] -.-> P2
  SDK -.-> P4
  SDK -.-> P5
```

## Status

| Status | Meaning |
|---|---|
| **Done** | In the code on this branch. |
| **In progress** | Work exists on a branch, or part of the item is in the code. |
| **Planned** | Decided, with a design, not started. |
| **Proposed** | Found while reading the code; not decided yet. |

## Tracks

| Track | What it delivers | Status |
|---|---|---|
| [Rust worker](rust-worker.md) | The Background webview replaced by a sandboxed Rust process on `passbolt-sdk`: 100 % Rust behind the interface and the tray popup. | In progress |
| [Migration phases](migration-phases.md) | The order of the move, phase by phase, with a way back per topic, for three webviews that become two. | In progress |
| [passbolt-sdk work](passbolt-sdk.md) | What the SDK must gain, and what stays in the app. | Planned |
| [Security hardening](security-hardening.md) | What is done (the D0 fixes, WebView2 hardening), and the next items, from the IPC to the clipboard. | In progress |
| [Desktop integration](desktop-integration.md) | The system tray and quick access popup (done), what they still lack, and passkeys. | In progress |
| [Bugs found in the code](bugs.md) | Functional defects spotted while writing these docs; some fixed by passbolt-desktop. | In progress |
| [Quality and tooling](quality-and-tooling.md) | The GitLab pipeline and what it still misses, stale tests, dead code and dependencies. | In progress |
| [Release and distribution](release-and-distribution.md) | Signing, production bundles, the product's name and identifier. | Proposed |

## Where the roadmap comes from

- The migration plan of the Rust worker, written after exploring the Background webview, the
  browser extension and `passbolt-sdk`.
- passbolt-desktop, the team's working version, now the base of the code: its tray, its WebView2
  hardening, its CI. See [What came from passbolt-desktop](../desktop/what-came-from-desktop.md).
- The `security/d0-hardening` branch, merged on the old `master` and kept on top of
  passbolt-desktop: see [Fixes kept on top](../desktop/fixes-kept-on-top.md).
- The `feat/rust-worker` branch: the first `passbolt-core` crate and its rPGP benchmark.
- What the authors of these docs found in the code: see the "Proposed" items.

## Next steps

- Start with the [Rust worker](rust-worker.md): it is the reason for most of the other items.
- Read [Security hardening](security-hardening.md) for what can be fixed before the worker.
