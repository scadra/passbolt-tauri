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
