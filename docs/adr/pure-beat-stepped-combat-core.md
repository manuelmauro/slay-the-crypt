---
type: Architecture Decision Record
title: Pure Beat-Stepped Combat Core
description: Combat rules live in a deterministic, Bevy-free module stepped once per beat; Bevy systems only translate input, time and presentation.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: proposed
deciders: []
---

# Pure Beat-Stepped Combat Core

## Status

Proposed

## Context

Combat (`combat` FR-006) is a strictly ordered sequence on each beat: the
player acts, slots are refilled, enemies act in room order, block expires,
Groove is settled. Each step reads what the previous one wrote. Expressed as
separate Bevy systems over components, that order would rest on system ordering
constraints scattered across plugins, and a test would need a full `App` and
several `update()` calls to observe one beat. The acceptance playthrough
(`basement-encounters` FR-004) needs to be checked beat for beat, which calls
for the rules to be deterministic and cheap to run.

## Decision

- The rules live in the `crypt-core` crate, which does not depend on Bevy, so
  the compiler enforces the boundary. Its `combat` module holds plain data
  types for the enemy row, the player, hand, piles and Groove, and one entry point,
  `Combat::resolve_beat(input: BeatInput) -> Vec<CombatEvent>`. `BeatInput`
  carries the action (a slot key, Space, release or none), the grade and the
  beat's position in its measure. The target is part of the core's state. `CombatEvent` records each thing
  that happened, in order: played, attacked, damaged, blocked, died, drew,
  reshuffled, Groove changed, room cleared, player died.
- The core is deterministic. The only source of randomness is the deck shuffle,
  which uses an in-crate SplitMix64 generator seeded per room, with a
  Fisher–Yates shuffle. Tests set the seed or the draw order directly.
- Bevy is the shell around it. The conductor and the judging system turn time
  and keys into `BeatInput`, one system calls `resolve_beat`, and the
  presentation systems play the resulting events as animations and sounds. UI
  entities mirror the core's state, and the core is the only source of truth
  for the rules.
- Timing is part of the core too: `encounter` judges presses against the beat
  grid and resolves each beat exactly once, `timing` grades and smooths song
  time, and `calibration` proposes offsets. Bevy hands them times and keys.
- Tests follow crypt-way §2. Rules are unit-tested against the core, the
  acceptance playthrough is a core test, and a headless-`App` test covers the
  wiring from key press to event.

## Consequences

- The order within a beat is explicit in one function and can be read top to
  bottom against `combat` FR-006.
- Rule tests need no Bevy `App`, run in microseconds, and work with
  `cargo mutants`.
- Combat state is represented twice: once in the core and once in the entities
  that display it. Presentation must never write game state. A change that does
  is a defect.
- Features that need ECS-style composition, if they arrive, are reconsidered
  in a new ADR rather than added to the core on the side.
