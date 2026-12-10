---
title: Roadmap
sidebar_position: 1
---

# Roadmap

See where Passbolt Desktop is going: a background written entirely in Rust on `passbolt-sdk`, a
hardened security model, and a codebase ready to ship.

Today the hidden Background webview runs the code of the browser extension and OpenPGP.js. The
main track of the roadmap replaces it with a Rust worker built on
[passbolt-sdk](https://github.com/scadra/passbolt-rust-sdk) and its rPGP engine. Every other
track either prepares that move or stands on its own.

```mermaid
flowchart LR
  D0["D0 hardening: done"] --> P0["Phase 0: spikes"]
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
| **Done** | Merged on `master`. |
| **In progress** | Work exists on a branch. |
| **Planned** | Decided, with a design, not started. |
| **Proposed** | Found while reading the code; not decided yet. |

## Tracks

| Track | What it delivers | Status |
|---|---|---|
| [Rust worker](rust-worker.md) | The Background webview replaced by a sandboxed Rust process on `passbolt-sdk`: 100 % Rust behind the interface. | In progress |
| [Migration phases](migration-phases.md) | The order of the move, phase by phase, with a way back per topic. | In progress |
| [passbolt-sdk work](passbolt-sdk.md) | What the SDK must gain, and what stays in the app. | Planned |
| [Security hardening](security-hardening.md) | The fixes already merged, and the next ones, from the IPC to the clipboard. | In progress |
| [Desktop integration](desktop-integration.md) | A system tray, and passkeys: in the workspace, from the desktop, and as the OS's passkey provider. | Proposed |
| [Bugs found in the code](bugs.md) | Functional defects spotted while writing these docs. | Proposed |
| [Quality and tooling](quality-and-tooling.md) | CI for the tests, stale tests, dead code and dependencies. | Proposed |
| [Release and distribution](release-and-distribution.md) | Signing, production bundles, the product's name and identifier. | Proposed |

## Where the roadmap comes from

- The migration plan of the Rust worker, written after exploring the Background webview, the
  browser extension and `passbolt-sdk`.
- The `security/d0-hardening` branch, merged on `master`.
- The `feat/rust-worker` branch: the first `passbolt-core` crate and its rPGP benchmark.
- What the authors of these docs found in the code: see the "Proposed" items.

## Next steps

- Start with the [Rust worker](rust-worker.md): it is the reason for most of the other items.
- Read [Security hardening](security-hardening.md) for what can be fixed before the worker.
