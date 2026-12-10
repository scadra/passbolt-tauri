# Users

User CRUD operations follow the same request/response pattern as resources: Rendered emits a topic, Rust forwards it to Background, Background calls the API and updates `chrome.storage.local["users"]`, the storage change propagates to Rendered.

Source: `src-tauri/src/topics/user_topics.rs`

---

## Operations

### List

**Topic**: `passbolt.users.get-all`

Returns the user list from Background's local storage (populated on workspace init). Read-only — no API call if the cache is warm. No storage update.

### Get current user

**Topic**: `passbolt.users.find-logged-in-user`

Returns the authenticated user's full profile. Background may refresh from the API if the cache is stale. No storage update.

### Create

**Topic**: `passbolt.users.create`

Admin-only. Background calls `POST /users`, then appends the new user to `chrome.storage.local["users"]`. Storage syncs to Rendered.

### Update

**Topic**: `passbolt.users.update`

Updates `first_name`, `last_name`, `role_id`. Background calls `PUT /users/{id}`, then replaces the matching entry in `chrome.storage.local["users"]`.

### Delete

**Topics**: `passbolt.users.delete-dry-run`, `passbolt.users.delete`

Admin-only. The dry-run validates whether the user owns resources that must be transferred before deletion — no storage update. The actual delete calls `DELETE /users/{id}` with an optional transfer payload, then removes the entry from `chrome.storage.local["users"]`.

### Update avatar

**Topic**: `passbolt.users.update-avatar`

Accepts a base64-encoded image and MIME type. Background calls `PUT /users/{id}/avatar`, then updates the avatar URL in `chrome.storage.local["users"]`.

### Resend invite

**Topic**: `passbolt.users.resend-invite`

Admin-only. Triggers a new invite email via the API. No storage update.

### Sync

**Topic**: `passbolt.users.update-local-storage`

Forces a full pull of the user list from the API into `chrome.storage.local["users"]`. Used after admin operations that affect multiple users.

---

## Storage

| Key | Content | Updated by |
|---|---|---|
| `users` | Full user list (profile, role, avatar URL, public key fingerprint) | `create`, `update`, `delete`, `update-avatar`, `update-local-storage` |

Syncs to Rendered via the standard localStorage IPC flow — see [[05 - Storage]].

---

## All topics

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.users.get-all` | List users | No |
| `passbolt.users.find-logged-in-user` | Get current user | No |
| `passbolt.users.create` | Create | Yes |
| `passbolt.users.update` | Update profile / role | Yes |
| `passbolt.users.delete-dry-run` | Validate deletion | No |
| `passbolt.users.delete` | Delete | Yes |
| `passbolt.users.update-avatar` | Update avatar | Yes |
| `passbolt.users.resend-invite` | Resend invite email | No |
| `passbolt.users.update-local-storage` | Full sync | Yes |
