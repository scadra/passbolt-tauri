---
title: Writing the docs
sidebar_position: 7
---

# Writing the docs

Write a page of this documentation, preview it locally and get it published on GitHub Pages.

The pages live in `docs/` as Markdown, readable on GitHub as they are. The `website/` folder turns
them into a [Docusaurus](https://docusaurus.io) site, and a GitHub Actions workflow publishes it.

## Every page

- Start with the front matter, then `# Title`, then one sentence saying what the page lets you
  do or explains.
- Address the reader as "you" and use the imperative for actions: "Build the webviews", "Run
  `npm run tauri:dev`".
- Keep paragraphs to one to three sentences. Put lists of facts in bullets or tables.
- Use task-oriented headings: "Reset the local account", "Add or change an IPC topic". Avoid
  "Misc" or "Notes".
- End with `## Next steps` (a page you follow) or `## Related` (a reference page): a few links,
  one line each.
- Use **bold** for what you click or press, and `code` for commands, files, functions, topics,
  fields and values.

## Be exact about the code

These pages document how the application works, so the code is the source of truth.

- Name files from the repository root: `src-tauri/src/services/auth_service.rs`,
  `apps/background-webview/src/shared/IPCHandler.js`.
- Name the real functions, structs, constants and topics: `determine_initial_mode`,
  `AllowedTopics`, `DOMAIN_SUFFIX`, `passbolt.background.save-account`.
- Read the code before you describe it. `CLAUDE.md` and older notes in `tauri/` predate some
  refactors (the services split, the `state/` folder, the `.passbolt.localhost` suffix): when
  they disagree with the code, the code wins.
- Do not guess. If something is unclear, say so in one sentence, or leave it out.

## Steps

Number the steps of a guide in their headings, one action each:

```md
## 1. Build the webviews

## 2. Start the app
```

List what the reader needs first, under `## Prerequisites`, when there is something.

## Callouts

Use Docusaurus admonitions, sparingly: one or two per page.

```md
:::note
Background the reader may need, or another way to do the same thing.
:::

:::tip
A shortcut.
:::

:::caution
What can break, or leak a secret.
:::
```

## Code and diagrams

- Give each block its language: `bash`, `rust`, `js`, `json`, `toml`, `text`. Name the file when
  the block is a file: ` ```toml title="src-tauri/Cargo.toml" `.
- Make every example runnable as written, with placeholders in capitals (`<UUID>`,
  `<REPOSITORY_URL>`), the same ones across the page.
- Show what a command prints in a separate ` ```text ` block, under the command.
- Draw diagrams as ` ```mermaid ` blocks: GitHub and the site both render them. Sequence
  diagrams suit IPC flows, flowcharts suit architecture and state diagrams suit the modes.
- Quote Mermaid labels that contain special characters, such as
  `A["passbolt://uuid.passbolt.localhost"]`, and avoid unquoted parentheses or braces.

## Markdown, not MDX

The site reads the `.md` pages as CommonMark (`markdown.format: "detect"` in
`website/docusaurus.config.js`), not MDX:

- No JSX and no tabs components.
- Keep `<` and `{` out of plain prose: write `<uuid>`, `{ status, body }` or `Arc<Mutex<T>>`
  inside backticks.

## Layout and links

- Each page starts with a front matter with `title` and `sidebar_position`.
- Each folder of `docs/` is a sidebar section: a `_category_.json` gives its `label` and
  `position`, and a `README.md` (`sidebar_position: 1`) is its index, with a table of its pages.
- Link between pages with the relative `.md` path (`../ipc/README.md`, `testing.md`): it works on
  GitHub and on the site.
- Write source paths in backticks rather than as links: a link to a file outside `docs/` breaks
  the site build.

```json title="docs/contributing/_category_.json"
{
  "label": "Contributing",
  "position": 8
}
```
