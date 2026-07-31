---
title: Security model and threat model
sidebar_position: 2
---

# Security model and threat model

Understand what each part of Passbolt Desktop is trusted with, what it can reach, and which layer stops it when it misbehaves.

## Design goals

Passbolt Desktop runs code it did not write: the React UI from `passbolt-styleguide`, the `passbolt-browser-extension` background code, OpenPGP.js and their dependencies. The security model assumes that any of this JavaScript can be buggy or compromised, and limits what a compromised script can do.

| Goal | How it is reached |
|---|---|
| Keep the private key and the passphrase away from the visible UI | They only travel between Rust and the Background webview. The Rendered webview never receives them as data. |
| Keep the visible UI off the network | The Rendered CSP has no `https:` source in `connect-src`. Only the Background webview reaches the server, and only through the Rust HTTP proxy. |
| Keep the Background webview off any server but the account's | `http_fetch_service::classify_origin` allows the trusted domain and `https://api.pwnedpasswords.com`, nothing else. |
| Keep both webviews on their own pages | Each webview has its own `passbolt://` origin, and an `on_navigation` guard refuses any other origin. |
| Let Rust decide, not JavaScript | Every message crosses Rust, which checks the topic against a whitelist and refuses topics reserved to Rust or to Background. |

## The trust boundaries

```mermaid
flowchart LR
  subgraph RV["Rendered webview - untrusted UI"]
    UI["React UI, styleguide"]
    ISO1["Isolation iframe hook"]
  end
  subgraph RUST["Rust core - trusted"]
    RTS["RenderedTopicService: whitelist, reserved topics"]
    BTS["BackgroundTopicService: native topics, response claiming"]
    PROTO["ProtocolService: passbolt:// assets and CSP"]
    HTTP["http_fetch_service: origin check, cookie jar"]
    NAV["navigation_service: navigation guards"]
    KR["KeyringService: OS keyring"]
    MEM["AuthState, CredentialCache: zeroized secrets"]
  end
  subgraph BG["Background webview - crypto worker"]
    EXT["browser extension, OpenPGP.js, private key"]
    ISO2["Isolation iframe hook"]
  end
  SRV[("Passbolt server")]
  HIBP[("api.pwnedpasswords.com")]
  OS[("OS keychain")]
  UI --> ISO1 --> RTS --> EXT
  EXT --> ISO2 --> BTS --> UI
  EXT -- "passbolt.http.fetch" --> HTTP
  HTTP -- "HTTPS, session cookies" --> SRV
  HTTP -- "HTTPS, no cookies" --> HIBP
  KR --- OS
  BTS --- MEM
  BTS --- KR
```

## What each webview can and cannot do

| Capability | Rendered webview | Background webview |
|---|---|---|
| Visible | Yes, the `Passbolt` window | No, `visible(false)` and `skip_taskbar(true)` |
| Holds the private key | No | Yes, received with `passbolt.account.set-current` |
| Holds the passphrase | Only while the user types it, then sends it to Background | Yes, in the browser extension's session storage after `passbolt.background.store-passphrase` |
| Network access | None: `connect-src` lists the IPC endpoints and its own origin only | None directly. HTTPS requests go through `passbolt.http.fetch` to Rust |
| Topics it may send to Rust | Any whitelisted topic except the reserved ones | Any topic: Rust handles native ones and forwards responses whose UUID is claimed |
| Tauri commands | `plugin:event\|emit`, `listen`, `unlisten` and `plugin:opener\|open_url`, filtered by the isolation hook | Same hook, but its capability grants no opener permission |
| Navigation | Its own origin, plus the MFA pages of the trusted domain while MFA is active | Its own origin only |
| New windows | Denied; whitelisted URLs open in the system browser | Denied |
| Clipboard, downloads, keyring | Through Background only | Through native topics handled in Rust |

## Threats and the layer that answers them

| Threat | Main control | Defence in depth |
|---|---|---|
| A compromised UI script tries to call the Passbolt API | Rendered CSP `connect-src` | No cookies in the Rendered webview outside MFA, Background-only proxy |
| A compromised UI script impersonates Background or Rust | Reserved topics in `AllowedTopics::is_allowed_from_rendered` | UUID validation of `requestId`, one-shot request IDs |
| Background answers a request that nobody made | `IpcState::claim_response` drops unknown response IDs | 30-minute TTL on request IDs |
| A script fetches a look-alike host (`trusted.com.attacker.com`) | `url_validation::is_trusted_origin` compares scheme, host and port | Same-origin-only redirect policy |
| Session cookies leak to a third party | `session_cookie_header` and `forwardable_headers` strip them | `harvest_cookies` ignores third-party `Set-Cookie` |
| A page navigates the webview to a phishing site | `on_navigation` guards | `on_new_window` returns `Deny` |
| A path traversal reads files through `passbolt://` | `..` checks before and after URL parsing | Assets come from `rust-embed`, not from the disk |
| A rotated key replaces the account key with another one | `key_validation::check_rotated_private_key` | Refuses an unencrypted private key |
| Secrets linger in memory | `Zeroizing` and `ZeroizeOnDrop` | One-shot `take_passphrase` |
| Secrets end up in logs | `describeMessage` in both `IPCHandler.js` | Cookie names and body sizes only in Rust debug logs |

:::caution
Some of these controls rely on assumptions about Tauri that do not fully hold in Tauri 2.10.3, notably the per-webview IPC listeners. Read [Known limitations](known-limitations.md) before you rely on a single layer.
:::

## Related

- [Webview isolation](webview-isolation.md)
- [IPC whitelisting and response interception](ipc-whitelisting.md)
- [Secrets lifecycle](secrets-lifecycle.md)
- [Architecture](../architecture/README.md)
