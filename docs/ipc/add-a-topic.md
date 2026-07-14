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
