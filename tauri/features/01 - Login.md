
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

## Step by step

### 1. User submits credentials

The Rendered webview sends the passphrase to the Background via IPC:

```
passbolt.auth.login → Background
payload: { passphrase }
```

### 2. Background authenticates

`DesktopAuthenticateController` runs:
1. Validates the passphrase against the cached PGP private key (`loginUserService.checkPassphrase`)
2. Fetches organization settings from the API (CSRF token, security policy)
3. Completes login with the server (`loginUserService.login`) — establishes the session cookie
4. Checks if MFA is required

If MFA is not required, Background emits `passbolt.auth.after-login` with the passphrase to Rust. If MFA is required, the flow branches — see [[02 - MFA]].

### 3. Rust caches the passphrase

Rust receives `passbolt.auth.after-login` and stores the passphrase in `AuthState`:

```rust
state.auth.set_passphrase(passphrase)  // Zeroizing<String>, memory only
```

The passphrase cannot be forwarded directly to the workspace Background because the webview is about to reload — the old JS context will be destroyed. Rust holds it across the reload.

### 4. Background navigates to workspace

Rust navigates the Background webview to its workspace URL:
```
passbolt://{uuid}.passbolt.localhost/apps/background-webview/index-workspace.html
```

The webview reloads. The auth JS context is destroyed. The workspace bundle starts fresh.

### 5. Account kit delivery

Once the workspace Background signals `passbolt.background.listener-ready`, Rust reads the account from the OS keyring and sends it:

```
passbolt.account.set-current → Background
payload: { accountMetadata, accountSecret }
```

**AccountMetadata** (public): domain, user ID, username, security token, server public key, theme, locale.

**AccountSecret** (private): user PGP private key (still passphrase-encrypted). Wrapped in `ZeroizeOnDrop` — memory is scrubbed when the struct is dropped.

Background initializes its account context (clears localStorage, mounts all workspace event listeners), then signals `passbolt.background.is-ready`.

### 6. Passphrase delivery — the 2-hop relay

On `passbolt.background.is-ready`, Rust delivers the cached passphrase:

```
passbolt.background.store-passphrase → Background
payload: passphrase
```

Rust immediately drops its copy (`state.auth.take_passphrase()` — the `Zeroizing` wrapper scrubs the memory). Background stores the passphrase in its `Config` object for the session — it is used to decrypt the private key on demand during workspace operations.

**Why the relay exists:** the passphrase must survive a webview reload. The Background JS context is destroyed when the webview navigates from auth to workspace. Rust is the only layer that persists across this transition, so it acts as the memory bridge. The passphrase is never written to disk.

### 7. Rendered navigates to workspace

Rust navigates the Rendered webview to the workspace URL. The bilateral handshake — `passbolt.background.is-ready` sent to Rendered and `passbolt.rendered.is-ready` sent to Background — signals both sides that the other is ready for IPC.

## IPC topics

| Topic | Direction | Purpose |
|---|---|---|
| `passbolt.auth.login` | Rendered → Background | Submit passphrase |
| `passbolt.auth.after-login` | Background → Rust | Authentication succeeded, carry passphrase |
| `passbolt.background.listener-ready` | Background → Rust | Workspace bundle ready, request account kit |
| `passbolt.account.set-current` | Rust → Background | Deliver account metadata + secret from keyring |
| `passbolt.background.is-ready` | Background → Rust | Account initialized, ready to receive passphrase |
| `passbolt.background.store-passphrase` | Rust → Background | Deliver cached passphrase for key decryption |
| `passbolt.rendered.is-ready` | Rust → Rendered | Background is ready — bilateral handshake complete |

## Credential storage

After first login (import flow), two entries are written to the OS keyring via `CredentialService`:

| Entry | Content | Store |
|---|---|---|
| `account-metadata` | Public account data (domain, user identity, security token, server key) | macOS Keychain / Windows Credential Manager / Linux Secret Service |
| `account-secret` | Armored PGP private key (passphrase-encrypted) | Same |

On subsequent logins, Rust reads both entries from the keyring and forwards them to the Background at step 5. The private key never leaves the keyring except during this delivery — and is `ZeroizeOnDrop` in Rust once it has been forwarded.

## Mode transitions

```
Auth mode
  ↓ user submits passphrase
  ↓ Background authenticates
  ↓ Rust caches passphrase
Background → Workspace mode
  ↓ account kit delivered
  ↓ passphrase delivered (2-hop relay completes)
Rendered → Workspace mode
  ↓ bilateral handshake
Both webviews in Workspace mode
```
