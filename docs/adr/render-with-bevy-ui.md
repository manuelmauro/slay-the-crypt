---
type: Architecture Decision Record
title: Render With Bevy UI
description: The demo draws its enemy row, timeline, hand and HUD entirely with bevy_ui nodes and images, with no 2D sprites, meshes or cameras beyond one Camera2d.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:44:50Z
status: draft
lifecycle: proposed
deciders: []
---

# Render With Bevy UI

## Status

Proposed

## Context

The demo screen is a row of up to three enemies, an eight-slot timeline, a four-card hand, a top bar, two side panels
and overlays (`demo` FR-009). All of it is boxes, text and small images laid
out in rows and columns. Bevy offers 2D sprites with a camera, meshes, or
`bevy_ui`'s flexbox nodes.

## Decision

- Every screen is built from `bevy_ui` nodes, text and `ImageNode` images under
  a single `Camera2d`.
- Each screen is spawned when its state is entered and tagged
  `DespawnOnExit(state)`.
- The in-room screen is spawned once, and per-frame systems update it from the
  combat core's state (`pure-beat-stepped-combat-core`). It never writes game
  state.
- Colours live in one palette (`src/ui.rs`).

## Consequences

- Layout is declarative and fixed at 1280×720 logical pixels. It doesn't scale
  with the window.
- There is no tweening apart from the playhead: hits, HP and notes change when
  they resolve. Hit or
  attack animation, if wanted, needs sprites or UI transforms and a new
  decision.
- Bevy's default font covers only basic characters, so UI strings stay ASCII.
