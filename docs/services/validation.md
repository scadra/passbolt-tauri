---
title: Validation helpers
sidebar_position: 5
---

# Validation helpers

This page documents the two pure validation modules: `url_validation` (origin comparison) and `key_validation` (a minimal OpenPGP packet reader).

Both live in `src-tauri/src/services/`, read no state, and are tested in `src-tauri/tests/services/url_validation.rs` and `src-tauri/tests/services/key_validation.rs`.

## url_validation

### is_trusted_origin

Check that a URL is on the same origin as a trusted domain.

```rust
pub fn is_trusted_origin(candidate_url: &str, trusted_domain: &str) -> bool
```

| Parameter | Description |
|---|---|
| `candidate_url` | The URL to check, for example `https://passbolt.example.com/users/me.json`. |
| `trusted_domain` | The reference origin, for example `https://passbolt.example.com` (a trailing slash is fine). |

Both strings are parsed with the `url` crate. The function returns true only when the scheme, the host and `port_or_known_default()` are equal. It returns false when either string fails to parse.

It replaces a `starts_with` comparison, which `https://passbolt.example.com.attacker.example` would pass.

| Candidate | Trusted | Result |
|---|---|---|
| `https://passbolt.example.com/api/users.json` | `https://passbolt.example.com` | true |
| `https://passbolt.example.com:443/` | `https://passbolt.example.com` | true |
| `https://passbolt.example.com.attacker.com/api/` | `https://passbolt.example.com` | false |
| `http://passbolt.example.com/api/` | `https://passbolt.example.com` | false |
| `https://passbolt.example.com:8443/api/` | `https://passbolt.example.com` | false |
| `not-a-valid-url` | `https://passbolt.example.com` | false |

Callers: `http_fetch_service::classify_origin` (Passbolt server and `https://api.pwnedpasswords.com`), `mfa_service::is_mfa_url` and `mfa_service::has_mfa_completed`.

Tests (11, in `tests/services/url_validation.rs`): `test_matching_origin`, `test_matching_origin_with_trailing_slash`, `test_subdomain_attack_blocked`, `test_scheme_mismatch_blocked`, `test_different_host_blocked`, `test_malformed_candidate_returns_false`, `test_malformed_trusted_returns_false`, `test_empty_strings_return_false`, `test_pwnedpasswords_origin`, `test_pwnedpasswords_subdomain_attack_blocked`, `test_port_mismatch_blocked`.

## key_validation

Rust has no OpenPGP library. `src-tauri/src/services/key_validation.rs` reads only the first packet of an armored block: enough to tell whether two blocks carry the same primary key and whether a private key is passphrase-protected. It verifies no signature and decrypts nothing.

Its only production caller is `settings_service::rotate_private_key`.

### check_rotated_private_key

Check that a private key may replace the account's private key.

```rust
pub fn check_rotated_private_key(
    private_armored: &str,
    account_public_armored: &str,
) -> Result<(), KeyCheckError>
```

| Parameter | Description |
|---|---|
| `private_armored` | The new `-----BEGIN PGP PRIVATE KEY BLOCK-----` sent by Background. |
| `account_public_armored` | `AccountMetadata::user_public_armored_key` from the keyring. |

Returns `Ok(())` when the public part of both primary keys is byte-for-byte equal and the private key is encrypted. Otherwise `KeyCheckError::DifferentKey`, `KeyCheckError::NotEncrypted`, or any parse error of either block.

### primary_key

Read the primary key of an armored block.

```rust
pub fn primary_key(armored: &str, kind: ArmorKind) -> Result<PrimaryKey, KeyCheckError>
```

Returns a `PrimaryKey`:

| Field | Type | Description |
|---|---|---|
| `public_part` | `Vec<u8>` | Version, creation time, algorithm and public key material: the bytes the fingerprint is computed over. |
| `is_encrypted` | `bool` | For a private key, true when the S2K usage octet after the public part is not 0. Always false for a public key. |

### dearmor

```rust
pub fn dearmor(armored: &str, kind: ArmorKind) -> Result<Zeroizing<Vec<u8>>, KeyCheckError>
```

Decodes the base64 body between `-----BEGIN PGP PUBLIC KEY BLOCK-----` (or `PRIVATE KEY BLOCK`) and the matching `END` line.

- Rejects input longer than `MAX_ARMORED_LENGTH` (256 KiB).
- Trims each line, so CRLF endings work.
- Skips armor headers (lines with a colon before the first blank line) and the CRC-24 line starting with `=`. The checksum is not verified.
- Returns the bytes in `Zeroizing`, because they may hold secret key material.

### ArmorKind

| Variant | Armor label | First packet tag | Packet name |
|---|---|---|---|
| `PublicKey` | `PUBLIC KEY BLOCK` | 6 | `public key` |
| `PrivateKey` | `PRIVATE KEY BLOCK` | 5 | `secret key` |

### What the packet reader supports

| Element | Supported |
|---|---|
| Packet headers | Old format (length types 0, 1, 2) and new format (one, two and five-octet lengths). Partial and indeterminate lengths are refused. |
| Key version 4 | Algorithm-aware walk: RSA 1-3 (2 MPIs), Elgamal 16 (3 MPIs), DSA 17 (4 MPIs), ECDH 18 (curve OID, MPI, KDF field), ECDSA 19 and EdDSA legacy 22 (curve OID, MPI), X25519 25 and Ed25519 27 (32 octets), X448 26 (56 octets), Ed448 28 (57 octets). |
| Key versions 5 and 6 | The four-octet key material length at offset 6 is used, whatever the algorithm. |
| Other versions | `UnsupportedVersion`. |

### KeyCheckError

| Variant | Message |
|---|---|
| `TooLarge` | the armored block is larger than 262144 bytes |
| `NotArmored(label)` | not an armored OpenPGP `label` |
| `InvalidBase64` | the armored block is not valid base64 |
| `MalformedPacket(reason)` | malformed OpenPGP packet: `reason` (`empty block`, `not a packet header`, `truncated packet`, `truncated packet length`, `partial length in a key packet`, `indeterminate length in a key packet`, `empty key packet`, `truncated key packet`, `truncated key material`, `missing secret key part`, `reserved curve OID length`) |
| `UnexpectedPacket(name)` | the block does not start with a `name` packet |
| `UnsupportedVersion(version)` | unsupported key version |
| `UnsupportedAlgorithm(id)` | unsupported public key algorithm |
| `NotEncrypted` | the private key is not protected by a passphrase |
| `DifferentKey` | the private key is not the key of the account |

### Tests

22 tests in `tests/services/key_validation.rs` build synthetic packets (`mpi`, `rsa_public_part`, `eddsa_public_part`, `packet`, `secret_key_packet`, `armor` helpers) and cover: encrypted and clear RSA private keys, an EdDSA public key, old-format packets, two-octet lengths, a version 6 key, CRLF without armor headers, wrong armor kind, wrong packet tag, missing END line, invalid base64, truncated packet and key material, partial length, unknown algorithm and version, the four outcomes of `check_rotated_private_key`, an unreadable account key, and an oversized block.

```bash
cargo test --manifest-path=src-tauri/Cargo.toml key_validation
```

## Related

- [Keyring and credentials](keyring-and-credentials.md): `rotate_private_key`, the caller of `key_validation`.
- [HTTP fetch and cookies](http-fetch-and-cookies.md): `classify_origin`, the main caller of `is_trusted_origin`.
- [MFA](mfa.md): the MFA URL checks.
- [Security](../security/README.md): the threats these helpers address.
