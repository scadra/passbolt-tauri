# User Settings

User settings are per-user preferences — distinct from organisation-wide admin settings. They span theme, locale, MFA setup, password generator, grid layout, and passphrase policy. Each area has its own topic group. All operations follow the standard Rendered → Rust → Background → API flow.

---

## Theme

Source: `src-tauri/src/topics/theme_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.themes.find-all` | List available themes | No |
| `passbolt.themes.change` | Apply selected theme | Yes — keyring (`account-metadata`) |

When the theme changes, Background updates the `theme` field in the OS keyring `account-metadata` entry via `AccountModel`. The new value is reflected immediately in the UI.

---

## Locale

Source: `src-tauri/src/topics/locale_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.locale.get` | Get current locale | No |
| `passbolt.locale.update-user-locale` | Change language preference | Yes — keyring (`account-metadata`) |

Same pattern as theme: the `locale` field in `account-metadata` is updated in the keyring.

---

## MFA setup

Source: `src-tauri/src/topics/mfa_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.mfa-policy.get-policy` | Get organisation MFA policy | No |
| `passbolt.mfa-policy.get-mfa-settings` | Get user's MFA settings | No |
| `passbolt.mfa-policy.has-user-postponed-user-setting-invitation` | Check if user dismissed the setup prompt | No |
| `passbolt.mfa-policy.postpone-user-setting-invitation` | Dismiss the MFA setup invitation | Yes — server |
| `passbolt.mfa-setup.verify-provider` | Verify provider during setup | No |
| `passbolt.mfa-setup.get-totp-code` | Get TOTP QR code for setup | No |
| `passbolt.mfa-setup.verify-totp-code` | Confirm TOTP enrollment | Yes — server |
| `passbolt.mfa-setup.verify-yubikey-code` | Confirm Yubikey enrollment | Yes — server |
| `passbolt.mfa-setup.remove-provider` | Remove a configured provider | Yes — server |
| `passbolt.mfa.disable-for-user` | Admin disables MFA for the user | Yes — server |

---

## Passphrase policies

Source: `src-tauri/src/topics/password_policies_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.user-passphrase-policies.find` | Get user's passphrase policy preferences | No |
| `passbolt.user-passphrase-policies.save` | Save preferences | Yes — server |

---

## Password generator

Source: `src-tauri/src/topics/password_generator_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.password-generator.settings` | Get / update generator preferences (length, charset, words) | Yes — server |

---

## Resource grid layout

Source: `src-tauri/src/topics/resource_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.resources.get-grid-setting` | Get column layout preferences | No |
| `passbolt.resources.set-grid-setting` | Save column layout preferences | Yes — server |

---

## Secret history display

Source: `src-tauri/src/topics/secret_history_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.secret-revisions.find-settings` | Get display preferences | No |
| `passbolt.secret-revisions.save-settings` | Save display preferences | Yes — server |
| `passbolt.secret-revisions.delete-settings` | Reset to defaults | Yes — server |

---

## Account recovery invitation

Source: `src-tauri/src/topics/account_recovery_topics.rs`

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.account-recovery.has-user-postponed-user-setting-invitation` | Check if user dismissed the setup prompt | No |
