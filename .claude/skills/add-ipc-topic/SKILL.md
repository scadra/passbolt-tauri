---
name: add-ipc-topic
description: Use when adding a new IPC topic that crosses Rendered webview, Background webview, or Rust backend in Passbolt Desktop. Covers the Rust constant, allowlist, routing handler, JS sender, and JS listener — the 5 spots that must stay in sync or messages drop silently.
---

# Add an IPC topic

## When to use

A new event must travel between any two of: Rendered webview, Background webview, Rust backend. Skip this skill if both ends already exist and you only wire a new listener.

## Decide before coding

1. **Direction**: Rendered → Background, Background → Rendered, *→ Rust, or Rust → *.
2. **Reply needed?** If yes, the response uses `requestId` as topic (one-shot).
3. **Naming**: `passbolt.<area>.<verb>` lowercase, kebab. Pick the matching `topics/<area>_topics.rs` module or create a new one.

## Checklist

1. **Rust constant** — add a line in `src-tauri/src/topics/<area>_topics.rs` inside `define_topics!`. See `examples/topics-module.rs`.
2. **Allowlist** — if Rendered → (Background or Rust), append to `AllowedTopics` in `src-tauri/src/models/messaging.rs`. Without this, `RenderedTopicService` rejects the message.
3. **Rust routing** — if Rust handles the topic itself, add a `match` arm in `services/background_topic_service.rs` (Background → Rust) or `services/rendered_topic_service.rs` (Rendered → Rust). Forwarding-only topics need no arm. See `examples/router-arm.rs`.
4. **JS sender** — `IPCHandler.getInstance().request(TOPIC_CONST, payload)` (or `.emit` for fire-and-forget). Never inline the string (rule `no-magic-ipc-topics`).
5. **JS listener** — register in the matching `apps/*/src/events/<area>Events.js` with `worker.port.on(TOPIC_CONST, async(requestId, …args) => { await new Controller(worker, requestId, …)._exec(…); })`. See `examples/event-listener.js`.
6. **Test** — controller test asserting `worker.port.emit(requestId, 'SUCCESS' | 'ERROR')`. Use the `webview-controller-test` skill.

## Verify

- Topic appears in `AreaTopics::*` (Rust) and the JS registry — grep should find zero string literals.
- `cargo test --manifest-path=src-tauri/Cargo.toml` passes.
- `cd apps/<webview> && npm test` passes.
- Manual: `npm run tauri:dev` then trigger the flow; check `RUST_LOG=debug` shows `[<TopicService>] Processing: passbolt.<area>.<verb>` and the listener fires.
