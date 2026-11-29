---
type: Architecture Decision Record
title: Pure Beat-Stepped Combat Core
description: Combat rules live in a deterministic, Bevy-free module stepped once per note; Bevy systems only translate input, time and presentation.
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

Combat is a strictly ordered sequence: a turn is composed, then its notes are
resolved one at a time in time order (`combat` FR-011 to FR-014), each reading
what the previous one wrote: a stagger moves later enemy notes, a Miss fails a
card and rules out the finisher, a death removes notes. Expressed as
separate Bevy systems over components, that order would rest on system ordering
constraints scattered across plugins, and a test would need a full `App` and
several `update()` calls to observe one note. The acceptance playthrough
(`basement-encounters` FR-004) needs to be checked note for note, which calls
for the rules to be deterministic and cheap to run.

## Decision

- The rules live in the `crypt-core` crate, which does not depend on Bevy, so
  the compiler enforces the boundary. Its `combat` module holds plain data
  types for the enemy row, the player, hand, piles, staff and Groove. Composing
  goes through methods that place and remove cards and are refused when a
  placement is invalid. Performing has one entry point that resolves the next
  note with its grade or a Miss and returns `Vec<CombatEvent>`, a record of
  each thing that happened, in order: resolved, failed, finisher, parried, countered,
  damaged, blocked, staggered, died, room cleared, player died.
- The core is deterministic. The only source of randomness is the deck shuffle,
  which uses an in-crate SplitMix64 generator seeded per room, with a
  Fisher–Yates shuffle. Tests set the seed or the draw order directly.
- Bevy is the shell around it. The conductor and the judging system turn time
  and keys into judged notes, one system hands them to the core, and the
  presentation systems play the resulting events as animations and sounds. UI
  entities mirror the core's state, and the core is the only source of truth
  for the rules.
- Timing is part of the core too: `encounter` schedules each performance on
  the song's measures and judges presses against the notes, resolving each note
  exactly once, `timing` grades and smooths song
  time, and `calibration` proposes offsets. Bevy hands them times and keys.
- Tests follow crypt-way §2. Rules are unit-tested against the core, the
  acceptance playthrough is a core test, and a headless-`App` test covers the
  wiring from key press to event.

## Consequences

- The order of a measure is explicit in the staff and can be read slot by slot
  against `combat` FR-011 to FR-014.
- Rule tests need no Bevy `App`, run in microseconds, and work with
  `cargo mutants`.
- Combat state is represented twice: once in the core and once in the entities
  that display it. Presentation must never write game state. A change that does
  is a defect.
- Features that need ECS-style composition, if they arrive, are reconsidered
  in a new ADR rather than added to the core on the side.
