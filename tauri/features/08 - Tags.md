# Tags

Tags are labels attached to resources for filtering and organisation. Unlike folders, tags are not cached in local storage — they are always fetched fresh from the API.

Source: `src-tauri/src/topics/tag_topics.rs`

---

## Operations

### Find all

**Topic**: `passbolt.tags.find-all`

Returns all tags for the current user. No storage update — result goes directly to the requesting component.

### Add to resources

**Topic**: `passbolt.tags.add-resources-tag`

Assigns a tag (by name, creating it if it doesn't exist) to one or more resources. Background calls the API, then updates `chrome.storage.local["resources"]` with the new tag associations.

### Update

**Topic**: `passbolt.tags.update`

Renames a tag. Background calls `PUT /tags/{id}` and updates the affected resource entries in local storage.

### Delete

**Topic**: `passbolt.tags.delete`

Removes a tag entirely. Background calls `DELETE /tags/{id}` and updates local storage to remove the tag from all resources that had it.

### Update resource tags

**Topic**: `passbolt.tags.update-resource-tags`

Replaces the full tag set on a single resource. Background calls the API with the new tag list, then updates `chrome.storage.local["resources"]`.

---

## Storage

Tags themselves have no dedicated local storage key — they live as embedded arrays on each resource entry in `chrome.storage.local["resources"]`. Write operations update the `resources` key and sync to Rendered via the standard flow.

---

## All topics

| Topic | Operation | Mutates storage |
|---|---|---|
| `passbolt.tags.find-all` | List all tags | No |
| `passbolt.tags.add-resources-tag` | Add tag to resources | Yes — `resources` |
| `passbolt.tags.update` | Rename tag | Yes — `resources` |
| `passbolt.tags.delete` | Delete tag | Yes — `resources` |
| `passbolt.tags.update-resource-tags` | Replace tags on a resource | Yes — `resources` |
