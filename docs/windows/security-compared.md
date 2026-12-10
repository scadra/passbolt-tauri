---
title: Security model compared
sidebar_position: 8
---

# Security model compared

Compare how the Windows app and Passbolt Desktop protect the private key, the passphrase and the bridge between the webviews, control by control, with what Tauri added and what it still has to port.

## Same trust model

Both apps rest on the same split, inherited from the Windows app:

| Party | Holds | Can reach the server | Trust |
|---|---|---|---|
| Rendered webview | Nothing secret beyond what the user types | No | Lowest: it shows server-provided data next to the UI |
| Background webview | The armored private key, the passphrase for the session | Windows: through the C# proxy and directly for pwnedpasswords. Tauri: only through Rust | Medium |
| Native layer | The keyring entries, the cookies, the routing | Yes | Highest |

What changed is how much the native layer trusts each webview. The Windows app trusted any whitelisted topic from either side; Tauri distinguishes the sender.
