
The login feature spans three execution contexts — Rendered webview, Background webview, and Rust — connected by IPC. The user enters a passphrase on screen; the private key is decrypted, the session is established with the server, and both webviews transition to workspace mode. Nothing sensitive is persisted during the flow: the passphrase lives in memory only and is zeroized after use.

## Entry point

Both webviews start in **Auth mode**, each loading its own bundle:
- Rendered loads `rendered-auth.js` → mounts the React login UI
- Background loads `background-auth.js` → registers auth event listeners, signals `passbolt.background.listener-ready` to Rust

## Flow

```mermaid
sequenceDiagram
    participant RV as Rendered
    participant RS as Rust
    participant BG as Background
    participant KR as OS Keyring

    RV->>BG: passbolt.auth.login {passphrase}
    BG->>BG: validate passphrase against PGP key
    BG->>BG: authenticate with API server
    BG->>RS: passbolt.auth.after-login {passphrase}

    RS->>RS: cache passphrase in AuthState (memory only)
    RS->>BG: navigate → workspace mode

    BG->>BG: reload with background-workspace.js
    BG->>RS: passbolt.background.listener-ready

    RS->>KR: read account metadata + secret
    RS->>BG: passbolt.account.set-current {metadata, secret}
    BG->>BG: initialize account context
    BG->>RS: passbolt.background.is-ready

    RS->>BG: passbolt.background.store-passphrase {passphrase}
    RS->>RS: drop cached passphrase (zeroized)
    BG->>BG: store passphrase in Config (session memory)

    RS->>RV: navigate → workspace mode
    RS->>RV: passbolt.rendered.is-ready
    RS->>BG: passbolt.background.is-ready (bilateral handshake)
```
