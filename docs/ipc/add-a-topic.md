---
title: Add a topic
sidebar_position: 11
---

# Add a topic

Follow these steps to let a new message through the IPC, from a plain request of the UI or the tray to a topic that Rust handles itself.

The skill `.claude/skills/add-ipc-topic/SKILL.md` gives the same procedure to Claude Code, with examples in `.claude/skills/add-ipc-topic/examples/`.

## Prerequisites

- The topic string, following `passbolt.<area>.<verb>`, lowercase, the verb in kebab case. When the topic comes from `passbolt-browser-extension` or `passbolt-styleguide`, copy the exact string from there.
- Know who sends it and who answers it. That decides which steps you need:

| Case | Example | Steps |
|---|---|---|
| A request of Rendered or the tray that Background answers | `passbolt.resources.find-details` | 1, 2, 3, 6 |
| An event of Background that Rendered must receive | `passbolt.progress.update` | 1, 2, 4, 6 |
| A topic Rust handles for Background | `passbolt.background.download-file` | 1 or 5, 2, 5, 6 |
| A topic Rust handles for Rendered or the tray | `passbolt.tray.hide-popup` | 1, 2, 5, 6 |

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

`define_topics!` is exported from `src-tauri/src/lib.rs`; the topic files use it without an import. Never write a topic as a string literal in Rust code: reference the constant, `ExampleTopics::FIND_ALL` (rule `.claude/rules/no-magic-ipc-topics.md`).

## 2. Add the module to the whitelist

A new struct is not in the whitelist until you list it in `AllowedTopics::default()`:

```rust title="src-tauri/src/models/messaging.rs"
let all_topic_sets: Vec<Vec<&str>> = vec![
    // ...
    example_topics::ExampleTopics::values(),
];
```

A new constant in an existing struct needs nothing more: `values()` picks it up.

If neither Rendered nor the tray may send the topic, also add it to the `reserved` list in the same function. Both webviews go through `is_allowed_from_rendered`, so one entry covers both. Reserve any topic that writes to the keyring, to the disk or to the clipboard, carries a secret, or changes the session.

## 3. Let Rendered or the tray send it, Background answer it

Nothing else is needed in Rust: `RenderedTopicService` forwards any allowed topic and registers its request ID with the origin, and `BackgroundTopicService` sends the answer whose topic is that request ID back to the same webview.

On the Background side, register a listener in the event group of the mode that needs it (`apps/background-webview/src/events/`, called from `main-workspace.js`, `main-auth.js` or `main-import.js`). Delegate to a controller whose `_exec` emits `SUCCESS` or `ERROR` on the request ID:

```js title="apps/background-webview/src/events/exampleEvents.js"
import {EXAMPLE_FIND_ALL} from "../enumerations/appEventEnumeration";
import FindAllExamplesController from "../controllers/findAllExamplesController";

const listen = function(worker, apiClientOptions, account) {
  worker.port.on(EXAMPLE_FIND_ALL, async requestId => {
    const controller = new FindAllExamplesController(worker, requestId, apiClientOptions, account);
    await controller._exec();
  });
};

export const ExampleEvents = {listen};
```

Call it from `listenToEvents` in `main-workspace.js`:

```js
ExampleEvents.listen(this.worker, apiClientOptions, account);
```

In Rendered or the tray, call it through the port:

```js
const items = await this.props.port.request(EXAMPLE_FIND_ALL);
```

Write the JS string once, in a topic file: `apps/background-webview/src/enumerations/appEventEnumeration.js` for Background, `apps/rendered-webview/src/topics/` for Rendered and the tray. A topic that `ExtQuickAccess` sends from the tray needs a listener in the auth mode as well as in the workspace when the popup uses it before sign-in: `main-auth.js` answers `passbolt.sso.get-local-configured-provider` and `passbolt.quickaccess.prepare-resource` for that reason.

## 4. Relay an event of Background to Rendered

`BackgroundTopicService` drops any non-UUID topic it does not match. Add an arm that relays the message:

```rust title="src-tauri/src/services/background_topic_service.rs"
t if t == ExampleTopics::UPDATE => {
    handlers::buffer_or_forward_to_rendered(app, state, ipc);
}
```

Use `buffer_or_forward_to_rendered`, not `forward_to_rendered`, so that the message waits in `pending_messages` until Background and Rendered are ready. It reaches Rendered only: `buffer_or_forward_to_rendered` copies the storage sync topics to the tray (`is_localstorage_sync_topic`), nothing else. To reach the tray too, extend that function.

If Background expects the user to answer, use `bg::handle_request_to_rendered` instead: it registers the `requestId` in `background_request_ids` so the answer of Rendered is routed back once. Only Rendered may answer it.

## 5. Handle the topic in Rust

For a topic Rust acts on:

1. Add the constant to `src-tauri/src/config.rs` next to the other native topics, or use the module constant.
2. Add the constant to the `native` list of `AllowedTopics::default()` if it is only in `config.rs`, and to `reserved` if Rendered and the tray must not send it.
3. Write the handler: in `src-tauri/src/services/topics/background_handlers.rs` for a topic from Background, in `rendered_handlers.rs` or `tray_handlers.rs` for a topic from Rendered or the tray. Keep it thin: read the payload with `unwrap_ipc_array` when it comes from `IPCHandler.request`, delegate to a service, answer with `IpcMessage::success` or `IpcMessage::error`.
4. Add the arm in `BackgroundTopicService::handle` or `RenderedTopicService::handle`.

A handler for Background answers with `forward_to_background`:

```rust title="src-tauri/src/services/topics/background_handlers.rs"
pub fn handle_example(app: &AppHandle, ipc: &IpcMessage) {
    use crate::models::ipc_message::unwrap_ipc_array;

    let Some(request_id) = ipc.request_id.clone() else {
        warn!("[BackgroundTopic] example: missing requestId");
        return;
    };
    let value = ipc.message.as_ref().map(unwrap_ipc_array).cloned();
    let result = crate::services::example_service::run(value);
    handlers::forward_to_background(app, &IpcMessage::success(&request_id, Some(result)));
}
```

```rust title="src-tauri/src/services/background_topic_service.rs"
config::BACKGROUND_EXAMPLE => bg::handle_example(app, &ipc),
```

A handler for Rendered or the tray takes the `WebviewOrigin` and answers with `forward_to_origin`, so the reply goes back on the channel the request came from:

```rust title="src-tauri/src/services/topics/rendered_handlers.rs"
pub fn handle_example_window(app: &AppHandle, ipc: &IpcMessage, origin: WebviewOrigin) {
    crate::services::example_service::show_window(app);
    if let Some(request_id) = ipc.request_id.as_deref() {
        handlers::forward_to_origin(app, &IpcMessage::success(request_id, None), origin);
    }
}
```

```rust title="src-tauri/src/services/rendered_topic_service.rs"
t if t == ExampleTopics::SHOW_WINDOW => {
    rv::handle_example_window(app, &ipc, origin);
}
```

The arms of `RenderedTopicService` do not check the origin: if only one of the two webviews may send the topic, check `origin` in the handler.

Validate the payload before you act on it: Background runs third-party code, and Rendered and the tray show untrusted content. Never log the content of `message`; it may hold a passphrase or a key. In JS, log through `Logger` (rule `.claude/rules/use-logger-not-console.md`) and describe a message with its shape, not its content.

## 6. Test it

Add Rust tests next to the existing ones:

| File | What to cover |
|---|---|
| `src-tauri/tests/models/messaging.rs` | The topic is allowed; a reserved topic is refused by `is_allowed_from_rendered`. |
| `src-tauri/tests/services/rendered_topic.rs` | Routing of the topic from Rendered and from the tray. |
| `src-tauri/tests/services/background_topic.rs` | Background routing and the native handler. |
| `src-tauri/tests/state/ipc_state.rs` | Any new bookkeeping in `IpcState`, such as a request ID and its origin. |

Run them:

```bash
cargo test --manifest-path=src-tauri/Cargo.toml
```

Add a JS test beside the events or controller file you changed (`<name>.test.js`), asserting that the controller emits `SUCCESS` or `ERROR` on the request ID; the skill `.claude/skills/webview-controller-test/SKILL.md` describes the pattern. Run `npm test` and `npm run lint` in `apps/background-webview` or `apps/rendered-webview`.

Then check the flow in the app: run `npm run tauri:dev` and look for `[RenderedTopic] Processing: passbolt.<area>.<verb>` or `[BackgroundTopic] Processing: passbolt.<area>.<verb>` in the log.

## Checklist

- The string is identical in Rust and in JS, and written once on each side.
- The struct is listed in `all_topic_sets`.
- Sensitive topics are in `reserved`.
- A topic from Background that Rendered needs has an arm in `BackgroundTopicService`.
- A Rust answer to Rendered or the tray goes through `forward_to_origin`.
- A listener exists in each mode where the topic is sent, the tray popup included.

## Related

- [Topic system](topic-system.md)
- [Topic catalog](topic-catalog.md)
- [Contributing](../contributing/README.md)
- [Security](../security/README.md)
