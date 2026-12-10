---
title: What improved, what regressed
sidebar_position: 6
---

# What improved, what regressed

Read the verdict of the port in four lists: what Tauri does better than the Windows app, what is a trade-off, what only changed shape, and what the Windows app did that Tauri does not do yet.

Each item says what the Windows app did, what Tauri does, and why. The full table is in [Side-by-side comparison](architecture-comparison.md).

## Improved

| Topic | Windows app | Tauri | Why it is better |
|---|---|---|---|
| Platforms | Windows only | macOS, Windows, Linux | One code base for every desktop. |
| Bridge isolation | Any page script can call `chrome.webview.postMessage` | Isolation iframe: only event `emit`, `listen`, `unlisten` and `opener` `open_url` pass, on four event names (`src/isolation/index.js`) | An injected script cannot reach other native commands. |
| Reserved topics | Rendered may send any listed topic, Background receives it as genuine | 22 topics refused from Rendered (`AllowedTopics::is_allowed_from_rendered`) | Rendered cannot hand Background an account, a passphrase or a session event. |
| Request IDs | One shared list, no expiry | Split by direction, one-shot, 30-minute TTL | A response cannot answer a request from the same side, nor answer twice. |
| Response claim | Any ID of the shared list is forwarded | `claim_response` drops responses nobody waits for; non-UUID unknown topics are dropped | Background cannot invent answers. |
| Message buffering | `canProceedMessage` buffers and forwards: duplicates on replay | Buffer or forward | Fixes double delivery. |
| Background network | Can reach the trusted domain and pwnedpasswords directly (CSP `connect-src`) | `connect-src` limited to IPC and its own origin; every call goes through `passbolt.http.fetch` | The webview holding the private key has no network of its own. |
| Index pages | Written to `LocalFolder\Webviews` on disk, deleted and rewritten at each mode change | Generated in memory per request | No file another process could alter; no disk churn. |
| Assets | Loose files in the install folder, served by virtual host | Embedded in the binary (`rust-embed`), served by `passbolt://` with path checks | Integrity tied to the binary. |
| Secrets in memory | Plain `string` | `Zeroizing` for the cached passphrase and secrets | Wiped on drop. |
| Rotated key | Saved without checks | `key_validation::check_rotated_private_key` against the stored public key | Prevents locking the user out or storing an unencrypted key. |
| Downloads | Raw filename | Sanitized filename, unique suffix | Path traversal blocked. |
| External links | Prefix list in C# | Same list, plus the `opener:allow-open-url` capability scope | Two layers. |
| Credential user name | Windows account name via `userAccountInformation` | Fixed `com.passbolt.desktop` | No extra OS capability; no dependency on the user's profile name. |
| Startup | Starts as a side effect of an `about:blank` navigation event | Explicit `determine_initial_mode` then `create_webviews` | Easier to follow and to test. |
| Native tests | 83 C# tests | 216 Rust tests | Better coverage of routing, validation and state. |
