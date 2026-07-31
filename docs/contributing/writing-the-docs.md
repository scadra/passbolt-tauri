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
