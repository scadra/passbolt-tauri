---
title: Topic system
sidebar_position: 9
---

# Topic system

This page explains how topics are declared in Rust with `define_topics!`, how they become the whitelist, and where the native topics live.

## What a topic is

A topic is a string, by convention `passbolt.<area>.<verb>`, for example `passbolt.resources.find-details`. It names what a message is about. The JS code of the extension and of the styleguide already uses these strings; the Rust side declares them only to know which ones to let through, and to match the ones it handles itself.
