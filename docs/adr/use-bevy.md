---
type: Architecture Decision Record
title: Use Bevy
description: Build the game on Bevy 0.20, with dynamic linking only for local development via just dev.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T22:56:25Z
status: stable
lifecycle: accepted
deciders: []
---

# Use Bevy

## Status

Accepted

## Context

slay-the-crypt is a 2D game written in Rust. It needs windowing, input, rendering, audio, asset loading and a way to structure game state, and the project is small enough that writing an engine is not worth it. Bevy provides all of these, and its ECS fits a game whose rules are data (cards, enemies, statuses) acted on by systems.

Bevy compiles slowly. A full build of the engine takes minutes, and statically relinking it after every change slows iteration.

## Decision

- Use Bevy, currently `0.20`, as the engine, with its default features.
- Optimise dependencies in dev builds (`[profile.dev.package."*"] opt-level = 3`) and the game crate lightly (`[profile.dev] opt-level = 1`), as Bevy's setup guide recommends.
- Enable `bevy/dynamic_linking` only through `just dev`, never in `Cargo.toml`, so release builds stay statically linked.
- Use the default macOS linker: on macOS it is already faster than LLD, so no `.cargo/config.toml` linker override is needed.

## Consequences

- Incremental dev builds relink only the game crate, so `just dev` iterates quickly.
- A shipped binary must be built without `just dev`; `just release` does that.
- Bevy releases break APIs between minor versions. Upgrading is a deliberate change that carries every caller with it, in line with crypt-way's no-backward-compatibility rule.
- Game logic can be tested headlessly with `MinimalPlugins`, without a window or GPU.
