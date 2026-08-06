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
