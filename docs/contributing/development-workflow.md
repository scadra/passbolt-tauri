---
title: Development workflow
sidebar_position: 2
---

# Development workflow

Make a change, build what it touches, try it in the app and open a pull request.

## 1. Branch from master

`master` is the main branch. Name your branch after the kind of change, as the existing ones do:
`fix/desktop-unknown-account`, `feat/rust-worker`, `security/d0-hardening`, `docs/github-pages`.

```bash
git switch master
git pull
git switch -c fix/<SHORT-NAME>
```
