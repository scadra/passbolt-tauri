---
title: Testing the webviews
sidebar_position: 11
---

# Testing the webviews

This page explains how to run the Jest suites and linters of the two webview apps, how their environments are set up, and what the tests cover.

## Prerequisites

Install the dependencies of each app once:

```bash
cd apps/background-webview && npm install
cd apps/rendered-webview && npm install
```

## Run the tests

Run the scripts from each app folder.

| Script | Command | What it runs |
|---|---|---|
| `npm test` | `jest` | Every `*.test.js` under the app. |
| `npm run test:unit` | `jest --no-cache ./src/` | The tests under `src/`, without the transform cache. |
| `npm run test:coverage` | `jest --no-cache ./src/ --coverage` | The same, with coverage. |

```bash
cd apps/background-webview && npm test
cd apps/background-webview && npx jest src/services/workspaceAccountService.test.js
cd apps/rendered-webview && npm test
```

Both configs add the `jest-junit` reporter, which writes `junit.xml` in the app folder. Coverage is collected from `src/**/*.{js}`, without `*.test.js` and `*.test.data.js`, in the `cobertura`, `lcov`, `html` and `text-summary` formats.

:::note
`apps/background-webview/junit.xml` and `apps/rendered-webview/junit.xml` are committed. They are outputs of past runs, not a reference: each run overwrites them.
:::
