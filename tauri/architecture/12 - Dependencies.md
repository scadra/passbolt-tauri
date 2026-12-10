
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

## JS: Background WebView

Source: `apps/background-webview/package.json`

| Dependency | Version | Maintainer | What it does | Why it's here |
|---|---|---|---|---|
| [@tauri-apps/api](https://github.com/tauri-apps/tauri/tree/dev/packages/api) | 2.6.0 | Tauri Program | JS bindings for Tauri events and core APIs | `IPCHandler` uses `listen`/`emit` to exchange messages with Rust |
| [openpgp](https://github.com/openpgpjs/openpgpjs) | 6.1.1 | ProtonMail / OpenPGP.js team | OpenPGP crypto: key generation, signing, encryption, decryption | Core crypto engine — all private key operations run here |
| [passbolt-browser-extension](https://github.com/passbolt/passbolt_browser_extension) | 5.11.1 | Passbolt SA | Full business logic: resource management, auth flow, API calls, key handling | The entire application domain — the background webview is a runtime host for this package |
| [passbolt-styleguide](https://github.com/passbolt/passbolt_styleguide) | 5.11.3 | Passbolt SA | Shared React UI components and model types | Used in the background for shared model definitions (not UI rendering) |
| [buffer](https://github.com/feross/buffer) | 6.0.3 | Feross Aboukhadijeh | Node.js `Buffer` polyfill for browsers | Extension code uses `Buffer` (a Node.js API); webpack injects this polyfill for the webview environment |
| [stream-browserify](https://github.com/browserify/stream-browserify) | 3.0.0 | Browserify contributors | Node.js `stream` polyfill for browsers | Some extension dependencies require stream APIs unavailable in WKWebView/WebView2 |
| [formdata-node](https://github.com/octet-stream/form-data) | 6.0.3 | Floatdrop | `FormData` implementation outside browsers | Fills the gap where the extension constructs multipart form data in a non-browser context |
| [setimmediate](https://github.com/YuzuJS/setImmediate) | 1.0.5 | YuzuJS | `setImmediate` polyfill | Extension code uses `setImmediate` which is absent in WKWebView |
| [validator](https://github.com/validatorjs/validator.js) | 13.7.0 | Chris O'Hara | String validation helpers | Used by the extension for input validation (URLs, emails, UUIDs) |

**Misclassification note:** `@babel/core`, `@babel/preset-react`, `npm`, `run`, and `build` are listed under `dependencies` in `package.json` but are build tools — they should be in `devDependencies`. They are excluded from the table above.

## JS: Rendered WebView

Source: `apps/rendered-webview/package.json`

| Dependency | Version | Maintainer | What it does | Why it's here |
|---|---|---|---|---|
| [@tauri-apps/api](https://github.com/tauri-apps/tauri/tree/dev/packages/api) | 2.6.0 | Tauri Program | JS bindings for Tauri events and core APIs | `IPCHandler` uses `listen`/`emit` to exchange messages with Rust |
| [@tauri-apps/plugin-opener](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/opener) | 2.4.0 | Tauri Program | Opens external URLs via the OS default browser | Used when the user clicks external links (help pages, Passbolt website) from the UI |
| [react](https://github.com/facebook/react) + [react-dom](https://github.com/facebook/react) | 17.0.2 | Meta | UI component framework | The entire Rendered webview is a React application |
| [react-router-dom](https://github.com/remix-run/react-router) | 5.2.0 | React Training | Client-side routing | Navigation between the auth, import, and workspace views |
| [react-i18next](https://github.com/i18next/react-i18next) | 11.8.5 | i18next team | Internationalisation bindings for React | All UI strings are translated via i18next; locale JSON files are served by the protocol handler |
| [passbolt-styleguide](https://github.com/passbolt/passbolt_styleguide) | 5.11.3 | Passbolt SA | Pre-built React components, themes, and fonts for the Passbolt UI | Provides the entire visible interface — the rendered webview is a shell that mounts these components |
| [prop-types](https://github.com/facebook/prop-types) | 15.8.1 | Meta | Runtime prop type checking for React components | Used throughout the styleguide component tree |
| [uuid](https://github.com/uuidjs/uuid) | 9.0.0 | UUID contributors | UUID v4 generation | Generates `requestId`s for IPC `request()` calls from the UI side |

**Misclassification note:** `copy-webpack-plugin` is listed under `dependencies` in `package.json` but is a webpack build tool — it should be in `devDependencies`. It is excluded from the table above.
