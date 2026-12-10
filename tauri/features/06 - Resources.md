# Resources

Resources are password entries. All CRUD operations follow the same pattern: Rendered emits a request, Rust forwards it to Background without transformation, Background calls the API and updates its local storage, the storage change propagates to Rendered via IPC.

Sources: `src-tauri/src/topics/resource_topics.rs`, `apps/background-webview/src/polyfill/storagePolyfill.js`, `apps/rendered-webview/src/shared/IPCHandler.js`

---

## Request/response pattern

Every operation uses the same correlation mechanism:

```
Rendered: IPCHandler.request(topic, payload)
    → generates requestId (UUID v4)
    → emits rendered-ipc-message {topic, requestId, message}
        ↓
Rust: RenderedTopicService
    → validates topic against AllowedTopics whitelist
    → tracks requestId (whitelist for response routing)
    → forwards to Background on background-ipc-forward
        ↓
Background: ResourceEvents listener
    → executes controller (API call)
    → emits response with requestId as the topic
        ↓
Rust: BackgroundTopicService
    → sees unknown topic that is a valid UUID → response forward
    → emits to Rendered on rendered-ipc-forward
        ↓
Rendered: IPCHandler
    → listens for requestId topic → resolves Promise
```

Rust does not inspect or transform resource messages. It is a validated forwarder.

---

## Operations

### Create

**Topic**: `passbolt.resources.create`

Rendered submits the resource DTO. Background's `CreateResourceController` calls `POST /resources` on the server, then writes the new resource into `chrome.storage.local["resources"]`. The storage change syncs to Rendered (see [Storage sync](#storage-sync) below). The response to Rendered carries the new resource UUID.

### Read

**Topics**:
- `passbolt.resources.find-details` — single resource with full metadata
- `passbolt.resources.find-all-ids-by-is-shared-with-group` — IDs shared with a group
- `passbolt.resources.find-all-by-ids-for-display-permissions` — resources for permission UI

Read-only. No storage update. Background queries the API and returns data directly to the request Promise. The `chrome.storage.local["resources"]` key is the pre-populated list used by the workspace; individual reads go to the API for fresh data.

### Update

**Topic**: `passbolt.resources.update`

Background's `UpdateResourceController` calls `PUT /resources/{id}`, then replaces the matching entry in `chrome.storage.local["resources"]`. Storage sync notifies Rendered.

### Delete

**Topic**: `passbolt.resources.delete-all`

Accepts an array of resource IDs. Background deletes each via `DELETE /resources/{id}`, removes the entries from `chrome.storage.local["resources"]`, and syncs to Rendered.

### Move

**Topic**: `passbolt.resources.move-by-ids`

Updates `folder_id` on the resource entries. Calls the API, updates `chrome.storage.local["resources"]` in place. No separate storage key for folder membership — the `folder_id` field on each resource is the source of truth.

### Share

**Topic**: `passbolt.share.resources.save`

Submits updated permission sets. Background calls `PUT /permissions`, then updates both `chrome.storage.local["resources"]` (permission counts) and `chrome.storage.local["permissions"]` (individual permission entries). Two storage sync messages are emitted.

### Decrypt secret

**Topic**: `passbolt.secret.find-by-resource-id`

Requests the encrypted secret from the API, decrypts it using the private key (unlocked by the session passphrase in `Config`). Returns the plaintext password to Rendered. Nothing is written to storage — decrypted secrets are never cached.

### Import

**Topic**: `passbolt.import-resources.import-file`

Parsed file (CSV, JSON, 1Password, etc.) is sent to Background. Background creates resources in bulk via the API, then replaces `chrome.storage.local["resources"]` with the full updated list.

### Export

**Topic**: `passbolt.export-resources.export-to-file`

Background fetches and decrypts all requested resources, formats the output, and returns a file blob to Rendered. Read-only — no storage update.

### Favorites

**Topics**: `passbolt.favorite.add`, `passbolt.favorite.delete`

Toggles the favorite flag on a resource. Updates `chrome.storage.local["resources"]` in place.

### Tags

**Topics**: `passbolt.tags.update-resource-tags`, `passbolt.tags.add-resources-tag`

Associates or removes tags on resources. Updates `chrome.storage.local["resources"]` and `chrome.storage.local["tags"]`.

### Grid settings

**Topics**: `passbolt.resources.get-grid-setting`, `passbolt.resources.set-grid-setting`

Saves column layout preferences. These go to a settings key in `chrome.storage.local`, not to `resources`.

---

## Storage sync

After every write operation, Background flushes the storage change before sending the response. This guarantees Rendered's local copy is updated before the request Promise resolves.

```
chrome.storage.local.set("resources", updatedList)
    ↓ storagePolyfill._flush() — forced, synchronous before response
background-ipc-message  {topic: passbolt.background.localstorage-update, key: "resources", value: ...}
    ↓
Rust: buffer_or_forward_to_rendered()
    ↓
rendered-ipc-forward  {topic: passbolt.rendered.localstorage-update, key: "resources", value: ...}
    ↓
Rendered: IPCHandler._handleEarlyStorageSync()
    → renderedStore.set("resources", value)
    → window.dispatchEvent(new StorageEvent {key: "resources"})
    ↓
React: ResourcesWebviewContext handles storage event → re-renders resource list
```

Writes are debounced at 50ms when not force-flushed. If Rendered is not yet loaded, messages are buffered in Rust and replayed on ready.

---

## Storage keys

| Key | Content | Synced to Rendered | Survives reload |
|---|---|---|---|
| `resources` | All resource entries (name, URL, username, metadata) | Yes | No — re-synced on workspace init |
| `permissions` | Permission entries per resource | Yes | No |
| `folders` | Folder hierarchy | Yes | No |
| `tags` | Tag definitions | Yes | No |
| `_passbolt_data` | Account/vault init blob | Yes | Yes (sessionStorage) |

Decrypted passwords are never stored. They are decrypted on demand and returned directly to the UI.

---

## All topics

| Topic | Operation |
|---|---|
| `passbolt.resources.create` | Create |
| `passbolt.resources.update` | Update |
| `passbolt.resources.delete-all` | Delete (one or many) |
| `passbolt.resources.find-details` | Read single |
| `passbolt.resources.find-all-ids-by-is-shared-with-group` | Read — shared with group |
| `passbolt.resources.find-all-by-ids-for-display-permissions` | Read — for permissions UI |
| `passbolt.resources.move-by-ids` | Move to folder |
| `passbolt.resources.update-local-storage` | Force full storage refresh |
| `passbolt.resources.update-local-storage-by-folder-parent-id` | Partial storage refresh by folder |
| `passbolt.resources.get-grid-setting` | Read column prefs |
| `passbolt.resources.set-grid-setting` | Save column prefs |
| `passbolt.secret.find-by-resource-id` | Decrypt secret |
| `passbolt.share.resources.save` | Update permissions |
| `passbolt.favorite.add` | Add to favorites |
| `passbolt.favorite.delete` | Remove from favorites |
| `passbolt.tags.update-resource-tags` | Update resource tags |
| `passbolt.tags.add-resources-tag` | Add tag to resources |
| `passbolt.export-resources.export-to-file` | Export |
| `passbolt.import-resources.import-file` | Import |
| `passbolt.secret-revisions.find-all-by-resource-id-for-display` | Password history |
| `passbolt.comments.find-all-by-resource` | Comments |
| `passbolt.resources.set-expiration-date` | Set expiry date |
