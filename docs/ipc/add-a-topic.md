---
title: Add a topic
sidebar_position: 11
---

# Add a topic

Follow these steps to let a new message through the IPC, from a plain request of the UI to a topic that Rust handles itself.

## Prerequisites

- The topic string, following `passbolt.<area>.<verb>`. When the topic comes from `passbolt-browser-extension` or `passbolt-styleguide`, copy the exact string from there.
- Know who sends it and who answers it. That decides which steps you need:

| Case | Example | Steps |
|---|---|---|
| A request of Rendered that Background answers | `passbolt.resources.find-details` | 1, 2, 3, 6 |
| An event of Background that Rendered must receive | `passbolt.progress.update` | 1, 2, 4, 6 |
| A topic Rust handles itself | `passbolt.background.download-file` | 1 or 5, 2, 4 or 5, 6 |

## 1. Declare the topic

Add the constant to the module of its area in `src-tauri/src/topics/`. For a new area, create a file:

```rust title="src-tauri/src/topics/example_topics.rs"
define_topics!(ExampleTopics {
    FIND_ALL => "passbolt.example.find-all",
    UPDATE => "passbolt.example.update",
});
```

and declare it in `src-tauri/src/topics/mod.rs`:

```rust title="src-tauri/src/topics/mod.rs"
pub mod example_topics;
```

`define_topics!` is exported from `src-tauri/src/lib.rs`; the topic files use it without an import.

## 2. Add the module to the whitelist

A new struct is not in the whitelist until you list it in `AllowedTopics::default()`:

```rust title="src-tauri/src/models/messaging.rs"
let all_topic_sets: Vec<Vec<&str>> = vec![
    // ...
    example_topics::ExampleTopics::values(),
];
```

A new constant in an existing struct needs nothing more: `values()` picks it up.

If Rendered must never send the topic, also add it to the `reserved` list in the same function. Do this for any topic that writes to the keyring, to the disk or to the clipboard, carries a secret, or changes the session.

## 3. Let Rendered send it, Background answer it

Nothing else is needed in Rust: `RenderedTopicService` forwards any allowed topic, and `BackgroundTopicService` forwards the answer whose topic is the request ID.

On the Background side, register a listener in the event group of the mode that needs it (`apps/background-webview/src/events/`, called from `main-workspace.js`, `main-auth.js` or `main-import.js`):

```js title="apps/background-webview/src/events/exampleEvents.js"
const listen = function(worker, apiClientOptions, account) {
  worker.port.on("passbolt.example.find-all", async requestId => {
    try {
      const items = await findAllExamples(apiClientOptions);
      worker.port.emit(requestId, "SUCCESS", items);
    } catch (error) {
      worker.port.emit(requestId, "ERROR", error);
    }
  });
};

export const ExampleEvents = {listen};
```

Call it from `listenToEvents` in `main-workspace.js`:

```js
ExampleEvents.listen(this.worker, apiClientOptions, account);
```

In Rendered, call it through the port:

```js
const items = await this.props.port.request("passbolt.example.find-all");
```

## 4. Relay an event of Background to Rendered

`BackgroundTopicService` drops any non-UUID topic it does not match. Add an arm that relays the message:

```rust title="src-tauri/src/services/background_topic_service.rs"
t if t == ExampleTopics::UPDATE => {
    handlers::buffer_or_forward_to_rendered(app, state, ipc);
}
```

Use `buffer_or_forward_to_rendered`, not `forward_to_rendered`, so that the message waits in `pending_messages` until Rendered is ready.

If Background expects the user to answer, use `bg::handle_request_to_rendered` instead: it registers the `requestId` in `background_request_ids` so the answer of Rendered is routed back once.
