---
title: Buffering and the ready handshake
sidebar_position: 7
---

# Buffering and the ready handshake

This page explains how Rust avoids sending messages to a webview that cannot receive them: the four readiness flags, the message buffer for Rendered, and the handshake that tells each webview the other one is up.
