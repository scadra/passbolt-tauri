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
