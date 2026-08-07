# Memory Security

Sensitive data that cannot be persisted (passphrase, private key) must still live in RAM during normal operation. Memory security is about ensuring that data is held in RAM only as long as strictly necessary, wiped immediately after use, and never cloned or leaked through normal code paths.

---

## Zeroize

The `zeroize` crate (RustCrypto) provides two mechanisms used in this project:

**`Zeroizing<T>`** — a wrapper that calls `zeroize()` on its contents when dropped. Used for short-lived sensitive values (the passphrase in transit).

**`ZeroizeOnDrop`** — a derive macro that implements `Drop` to zero all fields. Used for structs that must be scrubbed when they go out of scope (the account secret).

Without these, Rust's default drop frees memory but does not clear it. The freed bytes remain on the heap and are readable via forensic tools, heap dumps, or swap files until the OS reuses the page.

---

## The passphrase

Source: `src-tauri/src/state/auth_state.rs`

```rust
pub struct AuthState {
    passphrase: Mutex<Option<Zeroizing<String>>>,
}
```

The passphrase is stored as `Option<Zeroizing<String>>` inside a `Mutex`. The `Zeroizing` wrapper ensures that if the `Option` is replaced or the `Mutex` guard is dropped, the string bytes are zeroed before the memory is freed.

**Set** (`set_passphrase`): wraps the plain `String` in `Zeroizing::new()`.

**Take** (`take_passphrase`): one-shot consumption. The `Option` is set to `None`, dropping the `Zeroizing<String>` — which triggers the zero. The returned `String` is a clone of the content extracted before the zero. Subsequent calls return `None`.

```rust
pub fn take_passphrase(&self) -> Option<String> {
    self.passphrase.lock().unwrap().take().map(|z| z.as_str().to_owned())
}
```

The passphrase is only held during the 2-hop relay (auth → workspace webview transition). It is set when Background signals `AFTER_LOGIN` and consumed when Rust sends `STORE_PASSPHRASE` to the workspace Background. At no point during normal operation does the passphrase sit in `AuthState` for longer than a webview reload.

---
