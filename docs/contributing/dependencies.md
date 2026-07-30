---
title: Dependencies
sidebar_position: 5
---

# Dependencies

Every crate and npm package the project declares, the version it resolves to and what it does
here.

"Declared" is the requirement in `Cargo.toml` or `package.json`; "Locked" is the version of
`src-tauri/Cargo.lock` or of the `package-lock.json` next to it. The "Used in" column comes from
the imports of the code: a package no file imports says so.
