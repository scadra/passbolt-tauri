---
title: Rendered polyfills
sidebar_position: 9
---

# Rendered polyfills

This page describes the shims of the visible webview: how it marks itself as the desktop app, loads its locale files, opens external links and makes drag and drop work.

The files are in `apps/rendered-webview/src/polyfill/`. Unlike Background, Rendered needs no `chrome.*` API: the styleguide components only use the `port` and `storage` props.
