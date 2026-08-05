
All runtime dependencies across the three layers of the application: Rust backend, Background WebView, and Rendered WebView. Dev tools (webpack, eslint, jest, babel) are excluded — only production dependencies are listed. Misclassified entries (build tools placed in the wrong section) are noted below each table.

## Rust

Source: `src-tauri/Cargo.toml`

| Dependency                                                                                                                             | Version    | Maintainer             | What it does                                      | Why it's here                                                                                                       |
| -------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ---------------------- | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| [tauri](https://github.com/tauri-apps/tauri)                                                                                           | 2.10.3     | Tauri Program          | Multi-platform app framework (Rust + webview)     | Core runtime: webview creation, event system, protocol handler, isolation pattern                                   |
| [tauri-plugin-opener](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/opener)                                          | 2.5.3      | Tauri Program          | Opens URLs/files in the default OS application    | Opens external links (`help.passbolt.com`, etc.) from inside the app                                                |
| [tauri-build](https://github.com/tauri-apps/tauri/tree/dev/crates/tauri-build)                                                         | 2.5.6      | Tauri Program          | Build-time Tauri code generation                  | Required at compile time for the isolation pattern and capabilities system                                          |
| [keyring](https://github.com/hwchen/keyring-rs)                                                                                        | 3          | keyring-rs community   | Cross-platform OS credential storage              | Stores the armored PGP key + account metadata in macOS Keychain / Windows Credential Manager / Linux Secret Service |
| [reqwest](https://github.com/seanmonstar/reqwest)                                                                                      | 0.12       | Sean McArthur          | Async HTTP client                                 | Rust-side HTTP proxy: all API calls go through Rust, neither webview makes network requests directly                |
| [rust-embed](https://github.com/pyros2097/rust-embed)                                                                                  | 8.0        | pyros                  | Embeds file trees into the binary at compile time | Bakes both webview `dist/` folders into the binary — no filesystem access needed at runtime                         |
| [serde](https://github.com/serde-rs/serde) + [serde_json](https://github.com/serde-rs/json)                                            | 1.0        | Serde contributors     | Serialization/deserialization framework           | Deserializes IPC JSON strings into typed Rust structs; serializes state and API payloads                            |
| [uuid](https://github.com/uuid-rs/uuid)                                                                                                | 1.0        | UUID contributors      | UUID v4 generation                                | Generates random origins for webview isolation (`{uuid}.passbolt.local`) and IPC `requestId`s                       |
| [zeroize](https://github.com/RustCrypto/utils/tree/master/zeroize)                                                                     | 1          | RustCrypto             | Zeroes memory on drop                             | Wipes the PGP passphrase and account secret from RAM after use (`ZeroizeOnDrop`)                                    |
| [cookie](https://github.com/SergioBenitez/cookie-rs)                                                                                   | 0.18       | cookie-rs contributors | HTTP cookie parsing and building                  | Cookie polyfill bridge — reconstructs `Set-Cookie` state from Rust back to the extension                            |
| [arboard](https://github.com/1Password/arboard)                                                                                        | 3          | 1Password              | Clipboard read/write (cross-platform)             | Exposes clipboard access to the extension via a native IPC topic                                                    |
| [base64](https://github.com/marshallpierce/rust-base64)                                                                                | 0.22       | Alice Ryhl et al.      | Base64 encode/decode                              | Encodes binary key material for transport over JSON IPC                                                             |
| [url](https://github.com/servo/rust-url)                                                                                               | 2.5.8      | Servo project          | URL parsing and validation                        | Validates and parses `passbolt://` URLs in the protocol handler                                                     |
| [dirs](https://github.com/dirs-dev/dirs-rs)                                                                                            | 6.0        | dirs-dev               | Platform-standard directory paths                 | Locates the debug credentials folder (`~/.local/share/...`) in debug builds                                         |
| [regex-lite](https://github.com/rust-lang/regex)                                                                                       | 0.1        | Rust regex team        | Lightweight regex without Unicode tables          | Rewrites locale paths in the protocol handler without the full regex crate overhead                                 |
| [thiserror](https://github.com/dtolnay/thiserror)                                                                                      | 2          | David Tolnay           | Derive macro for `std::error::Error`              | Generates `Error` implementations for all service error enums                                                       |
| [log](https://github.com/rust-lang/log) + [env_logger](https://github.com/rust-cli/env_logger)                                         | 0.4 / 0.11 | Rust lang team         | Logging facade + env-variable backend             | Structured logging at all levels; level controlled via `RUST_LOG` at launch                                         |
| [objc2](https://github.com/madsmtm/objc2) + [objc2-web-kit](https://github.com/madsmtm/objc2/tree/main/framework-crates/objc2-web-kit) | 0.6 / 0.3  | madsmtm                | Safe Objective-C bindings for Apple frameworks    | **macOS only** — apply WKWebView hardening: disable devtools, context menu, swipe navigation, zoom                  |
| [windows](https://github.com/microsoft/windows-rs)                                                                                     | 0.61       | Microsoft              | Windows API bindings                              | **Windows only** — planned WebView2 hardening via `ICoreWebView2Settings`                                           |
| [webview2-com](https://github.com/wravery/webview2-rs)                                                                                 | 0.38       | wravery                | Safe Rust bindings for the WebView2 COM API       | **Windows only** — direct access to WebView2 settings and events not exposed by Tauri's abstraction layer            |

**Misclassification note:** `tauri-build` is declared under `[build-dependencies]` in `Cargo.toml`, not `[dependencies]`. It only exists at compile time and is not linked into the final binary. It is listed above for completeness but does not ship with the application.

### Why not write the platform bindings manually?

Three dependencies in the table are generated binding crates rather than hand-written libraries: `webview2-com`, `objc2 + objc2-web-kit`, and `windows`. The same rationale applies to all three.

**`webview2-com`** (Windows)

`webview2-com` is already a transitive dependency of Tauri 2.10 (present in `Cargo.lock` at 0.38.2). Adding it explicitly to `Cargo.toml` adds nothing to the binary — it only pins the version so a Tauri bump cannot silently change the COM interface version the code compiles against.

Writing the bindings manually would require:
- Declaring the vtables for each COM interface used: `ICoreWebView2Controller`, `ICoreWebView2`, `ICoreWebView2Settings`, `Settings3`, `Settings4`, `Settings5`, `Settings6`
- Each interface = a trait with every method in ABI order, including methods that aren't used (COM vtables are positional — skipping one corrupts all subsequent calls)
- The exact GUIDs (IIDs) from Microsoft's SDK — one wrong character causes `QueryInterface` to return `E_NOINTERFACE` silently
- All of this in `unsafe` FFI around `windows-core::Interface::cast`

That's approximately 150–200 lines of unsafe FFI that duplicate Microsoft's contract, and every new WebView2 SDK release adds `Settings7`, `Settings8`, etc. that would need manual maintenance.

Additionally, `webview2.controller()` in Tauri's public API already returns `ICoreWebView2Controller` from this crate — the type is part of Tauri's public surface. There is no way to avoid this crate once you access the controller.

**`objc2` + `objc2-web-kit`** (macOS)

The same reasoning applies on the Apple side. `objc2-web-kit` is generated from Apple's framework headers via `bindgen`. Writing the ObjC2 bindings manually would require declaring every selector and method signature for `WKWebView` and its private subclasses, in the correct encoding format (`@@:@`, `v@:@@`, etc.), and keeping them in sync with each macOS release. The class-level method swizzle on `WKContentView` already uses two selectors — the full hardening surface would require many more.

**`windows`** (Windows)

The `windows` crate is generated from Microsoft's WinMD metadata files — it is the official Microsoft-maintained binding for the Win32 and WinRT APIs. It is used here for the `Security_Credentials` feature (credential management). The alternative is raw `extern "system"` declarations with manual `HRESULT` handling and layout-exact structs, which Microsoft itself recommends against.
