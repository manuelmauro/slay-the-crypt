---
type: Architecture Decision Record
title: Content As Rust Data
description: For the demo, cards, enemies and rooms are typed Rust definitions, not loaded asset files.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: proposed
deciders: []
---

# Content As Rust Data

## Status

Proposed

## Context

The demo's content is small and fixed: five card designs, three enemies and
two rooms (`drummer-starter-deck`, `basement-enemies`, `basement-encounters`).
Loading it from asset files (RON or JSON through `bevy_asset`) would add a
schema, a loader, error handling for malformed files and asynchronous loading,
and the combat core (`pure-beat-stepped-combat-core`) would then depend on the
asset pipeline. The main benefit, editing without recompiling, matters little
while one person writes all the content alongside the code.

## Decision

- Cards, enemies and rooms are defined in Rust as `const` data or constructor
  functions in a `content` module, using the core's types.
- Card effects and enemy patterns are closed `enum`s that the core interprets
  with an exhaustive `match`. There are no closures or trait objects in the
  content.
- Every definition cites the PRD requirement it implements, for example
  `drummer-starter-deck FR-001`.

## Consequences

- The compiler checks every card, enemy and room, and a new effect variant
  cannot be forgotten in the interpreter.
- Tuning a number means recompiling. With `just dev` that is quick, but it is
  not live.
- This is revisited, in an ADR that supersedes this one, when content grows
  past the demo or when someone who doesn't write Rust needs to edit it.
