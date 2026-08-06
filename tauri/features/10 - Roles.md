# Roles

Roles define what a user can do in the organisation (`admin`, `user`). The role list is fetched from the API once and cached in local storage. It is read when building the create/update user forms.

Source: `src-tauri/src/topics/role_topics.rs`

---

## Operations

### Get all

**Topic**: `passbolt.role.get-all`

Returns the role list from Background's local storage. Read-only — no API call if the cache is warm.

### Sync

**Topic**: `passbolt.role.update-local-storage`

Forces a pull from the API into `chrome.storage.local["roles"]`. Called during workspace initialisation.

---

## Storage

| Key | Content | Updated by |
|---|---|---|
| `roles` | Array of role objects (`id`, `name`) | `passbolt.role.update-local-storage` |

Syncs to Rendered via the standard localStorage IPC flow — see [[05 - Storage]].

---

## All topics

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.role.get-all` | Get role list | No |
| `passbolt.role.update-local-storage` | Sync from API | Yes |
