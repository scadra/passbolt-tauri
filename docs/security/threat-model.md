---
title: Security model and threat model
sidebar_position: 2
---

# Security model and threat model

Understand what each part of Passbolt Desktop is trusted with, what it can reach, and which layer stops it when it misbehaves.

## Design goals

Passbolt Desktop runs code it did not write: the React UI and the quick access app from `passbolt-styleguide`, the `passbolt-browser-extension` background code, OpenPGP.js and their dependencies. The security model assumes that any of this JavaScript can be buggy or compromised, and limits what a compromised script can do.

| Goal | How it is reached |
|---|---|
| Keep the private key and the passphrase away from the visible UIs | The key only travels between the keyring, Rust and the Background webview. Rendered and the tray popup only see a passphrase the user types into them. |
| Keep the visible UIs off the network | The Rendered CSP, which the tray popup also gets, has no `https:` source in `connect-src`. Only Background reaches the server, and only through the Rust HTTP proxy. |
| Keep the Background webview off any server but the account's | `http_fetch_service::classify_origin` allows the trusted domain and `https://api.pwnedpasswords.com`, nothing else. |
| Keep each webview on its own pages | Each webview has its own `passbolt://` origin; Rendered and Background have an `on_navigation` guard that refuses any other origin. |
| Let Rust decide, not JavaScript | Every message crosses Rust, which checks the topic against a whitelist and refuses topics reserved to Rust or to Background. |

## The trust boundaries

```mermaid
flowchart LR
  subgraph UI["Visible webviews - untrusted UI"]
    RVUI["Rendered: React UI"]
    TRUI["Tray popup: ExtQuickAccess"]
    ISO1["Isolation iframe hook"]
  end
  subgraph RUST["Rust core - trusted"]
    RTS["RenderedTopicService: whitelist, reserved topics, origin tag"]
    BTS["BackgroundTopicService: native topics, response claiming"]
    PROTO["ProtocolService: passbolt:// assets and CSP"]
    HTTP["http_fetch_service: origin check, cookie jar"]
    NAV["navigation_service: navigation guards"]
    TRAY["tray_service: icon and menu"]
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
  RVUI --> ISO1
  TRUI --> ISO1
  ISO1 --> RTS --> EXT
  EXT --> ISO2 --> BTS --> RVUI
  BTS --> TRUI
  EXT -- "passbolt.http.fetch" --> HTTP
  HTTP -- "HTTPS, session cookies" --> SRV
  HTTP -- "HTTPS, no credentials" --> HIBP
  KR --- OS
  BTS --- MEM
  BTS --- KR
  TRAY --> NAV
```

## What each webview can and cannot do

| Capability | Rendered webview | Tray popup | Background webview |
|---|---|---|---|
| Visible | Yes, the `Passbolt` window; closing it hides it | On a tray click, hidden on focus loss | No, `visible(false)` and `skip_taskbar(true)` |
| Holds the private key | No | No | Yes, received with `passbolt.account.set-current` |
| Holds the passphrase | While the user types it in the sign-in form or a prompt | While the user signs in from the popup | Yes, in the browser extension's session storage after `passbolt.background.store-passphrase` |
| Shows decrypted secrets | Yes, on demand | Yes, on demand | Decrypts them |
| Network access | None: `connect-src` lists the IPC endpoints and its own origin | Same policy | None directly; HTTPS requests go through `passbolt.http.fetch` |
| Topics it may send to Rust | Any whitelisted topic except the 22 reserved ones | Same rules, on `tray-ipc-message` | Any topic: Rust handles native ones and forwards responses whose UUID is claimed |
| Answers a Background prompt | Yes, once per prompt | No | n/a |
| Tauri commands | `plugin:event\|emit`, `listen`, `unlisten` and `plugin:opener\|open_url`, filtered by the isolation hook | Same | Same hook; its capability grants no opener permission |
| Navigation | Its own origin, plus the MFA pages of the trusted domain while MFA is active | No guard | Its own origin only |
| New windows | Denied; whitelisted URLs open in the system browser | No handler | Denied |
| Clipboard, downloads, keyring | Through Background only | Through Background only | Through native topics handled in Rust |

## Threats and the layer that answers them

| Threat | Main control | Defence in depth |
|---|---|---|
| A compromised UI script tries to call the Passbolt API | CSP `connect-src` of Rendered and the popup | No session cookies in the visible webviews outside MFA, Background-only proxy |
| A compromised UI script impersonates Background or Rust | Reserved topics in `AllowedTopics::is_allowed_from_rendered`, on both visible channels | UUID validation of `requestId`, one-shot request IDs |
| Background answers a request that nobody made | `IpcState::claim_response` drops unknown response IDs | 30-minute TTL on request IDs |
| A response reaches the wrong visible webview | Each request ID is tagged with its `WebviewOrigin` | Only Rendered may answer a Background prompt |
| A script fetches a look-alike host (`trusted.com.attacker.com`) | `url_validation::is_trusted_origin` compares scheme, host and port | Same-origin-only redirect policy |
| Session cookies leak to a third party | `session_cookie_header` and `forwardable_headers` strip them | `harvest_cookies` ignores third-party `Set-Cookie` |
| A page navigates a webview to a phishing site | `on_navigation` guards of Rendered and Background | `on_new_window` returns `Deny` |
| A path traversal reads files through `passbolt://` | `..` checks before and after URL parsing | Assets come from `rust-embed`, not from the disk |
| A rotated key replaces the account key with another one | `key_validation::check_rotated_private_key` | Refuses an unencrypted private key |
| A failed sign-in deletes an established account | `import_pending`: only an account imported in this run and never signed in is rolled back | |
| Secrets linger in memory | `Zeroizing` and `ZeroizeOnDrop` | One-shot `take_passphrase`, `replace_private_key` wipes the old key |
| Secrets end up in logs | `describeMessage` in both `IPCHandler.js`; the tray listener logs sizes only | Cookie names and body sizes only in Rust debug logs |
| The host browser engine stores credentials or exposes tools | Native hardening: WebView2 autofill, password autosave, DevTools and accelerator keys off; WKWebView context menu removed | `browserSecurityPolyfill.js` in every visible entry point |

## The tray changes the picture

- **A second visible UI.** The popup runs `ExtQuickAccess` with the same topic rights as Rendered: it can sign in, search, decrypt and copy secrets. It is a second place where a compromised styleguide script would run, with its own origin and storage.
- **The app outlives its window.** Closing the main window hides it; on Windows, minimizing hides it too. The workspace stays unlocked in Background until the user picks **Lock** or **Quit** in the tray menu, or the server session expires.
- **Lock is local.** **Lock** unloads both main webviews and empties the cookie jar; it sends no logout to the server and leaves the popup as it was.

:::caution
Some of these controls rely on assumptions about Tauri that do not fully hold in Tauri 2.10.3, notably that a webview can only send on its own channel. Read [Known limitations](known-limitations.md) before you rely on a single layer.
:::

## Related

- [Webview isolation](webview-isolation.md)
- [IPC whitelisting and response interception](ipc-whitelisting.md)
- [Secrets lifecycle](secrets-lifecycle.md)
- [System tray](../services/tray.md)
- [Architecture](../architecture/README.md)
