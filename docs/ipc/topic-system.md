---
title: Topic system
sidebar_position: 9
---

# Topic system

This page explains how topics are declared in Rust with `define_topics!`, how they become the whitelist, and where the native topics live.

## What a topic is

A topic is a string, by convention `passbolt.<area>.<verb>`, for example `passbolt.resources.find-details`. It names what a message is about. The JS code of the extension and of the styleguide already uses these strings; the Rust side declares them only to know which ones to let through, and to match the ones it handles itself.

## The `define_topics!` macro

It is declared at the top of `src-tauri/src/lib.rs`, before `pub mod topics;`, with `#[macro_export]`:

```rust
#[macro_export]
macro_rules! define_topics {
    ($name:ident { $($const_name:ident => $value:expr),* $(,)? }) => {
        pub struct $name;

        impl $name {
            $(pub const $const_name: &'static str = $value;)*

            pub fn values() -> Vec<&'static str> {
                vec![$($value),*]
            }
        }
    };
}
```

For one invocation it generates:

- an empty `pub struct` with the given name;
- one `pub const NAME: &'static str` per entry;
- `values()`, which returns every string of the struct, in declaration order.

### Example

`src-tauri/src/topics/favorite_topics.rs`:

```rust
define_topics!(FavoriteTopics {
    ADD => "passbolt.favorite.add",
    DELETE => "passbolt.favorite.delete",
});
```

expands to:

```rust
pub struct FavoriteTopics;

impl FavoriteTopics {
    pub const ADD: &'static str = "passbolt.favorite.add";
    pub const DELETE: &'static str = "passbolt.favorite.delete";

    pub fn values() -> Vec<&'static str> {
        vec!["passbolt.favorite.add", "passbolt.favorite.delete"]
    }
}
```

The topic services compare against the constants in `match` guards:

```rust
t if t == AuthenticationTopics::AFTER_LOGIN => bg::handle_after_login(app, state, &ipc),
```
