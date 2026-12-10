# Import

There are two distinct import flows: **account import** (first-run setup, `AppMode::Import`) and **resource import** (CSV/KeePass/1Password into the vault, workspace only).

---

## Account import

Account import is the first-run flow. On boot, Rust reads the OS keyring — if no account exists, both webviews load the Import bundle instead of Auth.

Source: `src-tauri/src/services/account_service.rs`, `apps/background-webview/src/events/authImportEvents.js`

### Mode determination

```rust
// webview_service.rs — on every boot
let mode = if keyring.has_account() { AppMode::Auth } else { AppMode::Import };
```

Both webviews load mode-specific bundles: `index-import.html` / `background-import.js`.

### Flow

```mermaid
sequenceDiagram
    participant RV as Rendered
    participant BG as Background
    participant RS as Rust
    participant KR as OS Keyring

    RV->>BG: passbolt.background.verify-account-kit {kit}
    BG->>BG: parse kit, validate structure
    BG-->>RV: parsed account (domain, username, public key)

    RV->>BG: passbolt.auth-import.verify-passphrase {passphrase}
    BG->>BG: decrypt private key, verify passphrase matches
    BG-->>RV: SUCCESS

    RV->>BG: passbolt.auth-import.import-account
    BG->>RS: passbolt.background.save-account {metadata, secret}
    RS->>KR: create_account(metadata, secret)
    RS->>RS: set trusted domain, set AppMode::Auth
    RS->>RS: navigate both webviews → Auth mode
    BG->>RS: passbolt.background.is-ready (Auth bundle loaded)
    RS-->>RV: resolve import-account Promise
    RV->>BG: passbolt.auth-import.sign-in {passphrase}
```

### Steps

**1. Verify account kit**

`passbolt.background.verify-account-kit` — Background parses the uploaded recovery kit file, validates its structure, and stores it in `AuthImportStorageService` (runtime memory only). Returns the parsed account (domain, username, public key) to Rendered for display.

**2. Verify passphrase**

`passbolt.auth-import.verify-passphrase` — Background decrypts the private key from the kit using the provided passphrase. If decryption succeeds, the passphrase is stored in `AuthImportStorageService`. Nothing is written to disk at this stage.

**3. Import account**

`passbolt.auth-import.import-account` — Background retrieves the account kit + passphrase from `AuthImportStorageService` and emits `passbolt.background.save-account` to Rust.

Rust's `account_service::save_account()` does:
- Writes `account-metadata` and `account-secret` to the OS keyring
- Sets the trusted domain in `NavigationState`
- Sets `AppMode::Auth`
- Navigates both webviews to their Auth URLs

Once the Background Auth bundle boots and signals ready, Rust resolves the pending `import-account` Promise. Rendered proceeds to sign-in.

**4. Sign-in**

`passbolt.auth-import.sign-in` — runs the normal login flow from this point. See [[01 - Login]].

### Topics

| Topic | Direction | Purpose |
|---|---|---|
| `passbolt.background.verify-account-kit` | Rendered → Background | Parse and validate recovery kit |
| `passbolt.auth-import.verify-passphrase` | Rendered → Background | Verify passphrase against private key |
| `passbolt.auth-import.import-account` | Rendered → Background | Trigger account save |
| `passbolt.background.save-account` | Background → Rust | Write account to OS keyring |
| `passbolt.auth-import.sign-in` | Rendered → Background | Authenticate after import |

### Mode transition

```
AppMode::Import → AppMode::Auth (on save-account)
```

---

## Resource import

Resource import runs in Workspace mode. The user uploads a file (CSV, 1Password, KeePass); Background parses, encrypts, and creates the resources via the API.

Source: `src-tauri/src/topics/import_export_topics.rs`

**Topic**: `passbolt.import-resources.import-file`

### Flow

1. Rendered sends the file content and format to Background
2. Background (browser extension `ImportResourcesEvents`) parses the file by format
3. Each entry is validated, encrypted with the user's public key, and created via `POST /resources`
4. `chrome.storage.local["resources"]` is updated and syncs to Rendered
5. Progress notifications are forwarded to Rendered during the operation

Supported formats: CSV, 1Password (`.1pif`), KeePass (`.kdbx`), Bitwarden JSON.

### Topics

| Topic | Direction | Purpose |
|---|---|---|
| `passbolt.import-resources.import-file` | Rendered → Background | Import passwords from file |
