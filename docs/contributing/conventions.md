---
title: Conventions
sidebar_position: 3
---

# Conventions

Follow the naming, style and commit rules the codebase already uses, in Rust and in JavaScript.

## Names: no single letters

The project rule `.claude/rules/no-shortcut-variables.md` applies to every contributor, human or
not:

> No single-letter variable names. Use full descriptive names: `path` not `p`, `data` not `d`,
> `file` not `f`, `message` not `m`, `value` not `v`. Applies to match bindings, closures, and
> all parameters in both Rust and JavaScript.

```rust
// No
.map_err(|e| AppError::CredentialError(format!("Keyring write error: {}", e)))

// Yes
.map_err(|error| AppError::CredentialError(format!("Keyring write error: {}", error)))
```

Some older code still has short names (`rv_uuid`, `bg_uuid`, `t if t == ...` match guards, `e`
in a few `Err(e)` arms). Do not copy them; rename them when you touch the lines.
