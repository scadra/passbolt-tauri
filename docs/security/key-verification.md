---
title: Key verification
sidebar_position: 11
---

# Key verification

See how the app checks the server's identity at sign-in, and how Rust checks a rotated private key before it replaces the one in the keyring.

## Verify the server key

The server's OpenPGP public key is saved with the account at import, in `account-metadata.server_public_armored_key`. At sign-in, the Rendered auth app asks Background to verify the server with `passbolt.auth.verify-server-key`. Rust only routes the message; the check runs in the Background webview, with the browser extension's GPGAuth code.

| Topic | Background controller | Role |
|---|---|---|
| `passbolt.auth.verify-server-key` | `DesktopServerKeyVerifier` (`apps/background-webview/src/controllers/authVerifyServerKeyDesktopController.js`), registered in `events/authEvents.js` | Extends the extension's `AuthVerifyServerKeyController`: GPGAuth verify stage against the stored server key. |
| `passbolt.auth.get-server-key` | Extension `GetServerKeyController` | Fetches the key the server presents now. |
| `passbolt.auth.replace-server-key` | Extension `ReplaceServerKeyController` | Accepts a new server key after the user confirms. |

`DesktopServerKeyVerifier` overrides one method of the extension's controller: `onVerifyError` turns a `no user associated` error into an `AccountNotFoundError` ("The server does not know this account anymore: it may have been deleted, or its key replaced. Import the account again.") instead of removing its iframe and handing the tab over to the server, as the extension does in a browser. Any other error goes to the extension's own handling.

The same file also exports `AuthVerifyServerKeyDesktopController`, which logs the session out with `AuthModel.logout()` and verifies again when the server says `x-gpgauth-authenticated should be set to false during the verify stage`. No event listener uses it: `authEvents.js` instantiates `DesktopServerKeyVerifier` directly.

All of these requests go through the Rust HTTP proxy, so they only reach the trusted domain (see [Network access](network-access.md)).

:::note
Rust has no topic that writes `server_public_armored_key` back to the keyring. Whatever `ReplaceServerKeyController` saves stays in the Background webview's storage polyfills; Rust does not update the `account-metadata` entry, which keeps the server key recorded at import.
:::

## Check a rotated private key

When the user changes the passphrase, Background re-encrypts the private key and sends it with `passbolt.background.rotate-private-key`. Writing the wrong block would lock the user out at the next sign-in, or leave the key unencrypted in the keyring. `settings_service::rotate_private_key` therefore calls `key_validation::check_rotated_private_key` first, against the `user_public_armored_key` of the stored metadata:

```rust title="src-tauri/src/services/key_validation.rs"
pub fn check_rotated_private_key(
    private_armored: &str,
    account_public_armored: &str,
) -> Result<(), KeyCheckError> {
    let private_key = primary_key(private_armored, ArmorKind::PrivateKey)?;
    let account_key = primary_key(account_public_armored, ArmorKind::PublicKey)?;
    if private_key.public_part != account_key.public_part {
        return Err(KeyCheckError::DifferentKey);
    }
    if !private_key.is_encrypted {
        return Err(KeyCheckError::NotEncrypted);
    }
    Ok(())
}
```

Only when the check passes does Rust write the key with `KeyringService::update_private_key` and replace the cached copy with `CredentialCache::replace_private_key`. Otherwise it logs `Refusing the rotated private key` and changes nothing.

### What the parser reads

Rust has no OpenPGP library. `key_validation` reads only the primary key packet of an armored block: enough to compare two keys and see whether a secret key is protected. It verifies no signature and decrypts nothing.

| Step | Function | Rule |
|---|---|---|
| Size | `dearmor` | At most `MAX_ARMORED_LENGTH = 256 * 1024` bytes |
| Armor | `dearmor` | Needs `-----BEGIN PGP PRIVATE KEY BLOCK-----` or `PUBLIC KEY BLOCK` and the matching `END` line. Skips armor headers and the CRC-24 line (not verified). Decodes into `Zeroizing<Vec<u8>>`. |
| First packet | `first_packet` | Old or new packet format. Refuses partial and indeterminate lengths and truncated packets. |
| Packet tag | `primary_key` | Tag 5 (secret key) for a private block, tag 6 (public key) for a public block |
| Public part | `public_part_length` | Version 4: walks the key material per algorithm (RSA 1 to 3, Elgamal 16, DSA 17, ECDH 18, ECDSA 19, EdDSA 22, X25519 25, X448 26, Ed25519 27, Ed448 28). Versions 5 and 6: uses the four-octet key material length. Other versions and algorithms are refused. |
| Same key | `check_rotated_private_key` | The public parts (version, creation time, algorithm, key material: what the fingerprint is computed over) must be byte-identical |
| Protected | `primary_key` | The S2K usage octet after the public part must not be `0` |

| `KeyCheckError` | Meaning |
|---|---|
| `TooLarge` | Block larger than 256 KiB |
| `NotArmored` | Missing or mismatched `BEGIN`/`END` lines |
| `InvalidBase64` | Body is not base64 |
| `MalformedPacket` | Truncated or unsupported packet framing |
| `UnexpectedPacket` | First packet is not the expected key packet |
| `UnsupportedVersion`, `UnsupportedAlgorithm` | Key version or algorithm not handled |
| `NotEncrypted` | Secret key in the clear |
| `DifferentKey` | Not the account's key |

## Related

- [OS credential storage](credential-storage.md)
- [Private key and passphrase lifecycle](secrets-lifecycle.md)
- [Services](../services/README.md)
