# Folders

Folders organise resources into a hierarchy. CRUD operations follow the standard Rendered → Rust → Background pattern. One topic — `move-strategy.request` — is handled differently: it is forwarded to Rendered (not Background) to display an interactive dialog.

Source: `src-tauri/src/topics/folder_topics.rs`

---

## Operations

### Create

**Topic**: `passbolt.folders.create`

Background calls `POST /folders`, then updates `chrome.storage.local["folders"]`. Storage syncs to Rendered.

### Update

**Topic**: `passbolt.folders.update`

Renames the folder. Background calls `PUT /folders/{id}`, updates local storage.

### Delete

**Topic**: `passbolt.folders.delete`

Background calls `DELETE /folders/{id}`, removes the entry from local storage.

### Find details

**Topic**: `passbolt.folders.find-details`

Returns full folder details. Read-only — no storage update.

### Move

**Topic**: `passbolt.folders.move-by-id`

Moves a folder to a new parent. Background calls the API to update `folder_parent_id`, then updates `chrome.storage.local["folders"]`.

### Move strategy dialog

**Topic**: `passbolt.folders.move-strategy.request`

When moving a folder that contains resources shared with other users, a conflict arises — the user must decide how to handle permissions for the children. Background emits this topic to ask Rendered to show the move-strategy dialog.

This is the one folder topic with special Rust routing: `BackgroundTopicService` forwards it to **Rendered** (not Background), because it originates from Background and needs to reach the UI.

```
Background emits move-strategy.request
    ↓
Rust: BackgroundTopicService — special case, forward to Rendered
    ↓
Rendered: shows move-strategy dialog
    ↓
User picks strategy → Rendered emits response back to Background
```

### Sync

**Topic**: `passbolt.folders.update-local-storage`

Forces a full pull from the API into `chrome.storage.local["folders"]`. Called during workspace initialisation.

### Select and scroll

**Topic**: `passbolt.folders.select-and-scroll-to`

UI event: tells Rendered to highlight and scroll to a specific folder in the tree. No API call, no storage update.

---

## Storage

| Key | Content | Updated by |
|---|---|---|
| `folders` | Full folder hierarchy (id, name, folder_parent_id, permissions) | `create`, `update`, `delete`, `move-by-id`, `update-local-storage` |

Syncs to Rendered via the standard localStorage IPC flow — see [[05 - Storage]].

---

## All topics

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.folders.create` | Create | Yes |
| `passbolt.folders.update` | Rename | Yes |
| `passbolt.folders.delete` | Delete | Yes |
| `passbolt.folders.find-details` | Read details | No |
| `passbolt.folders.move-by-id` | Move to new parent | Yes |
| `passbolt.folders.move-strategy.request` | Ask Rendered for move strategy | No |
| `passbolt.folders.update-local-storage` | Full sync | Yes |
| `passbolt.folders.select-and-scroll-to` | UI scroll hint | No |
