---
type: Architecture Decision Record
title: Pure Beat-Stepped Combat Core
description: Combat rules live in a deterministic, Bevy-free module stepped once per slot; Bevy systems only translate input, time and presentation.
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

Combat is a strictly ordered sequence: a round is dealt and its enemy notes
written, then its slots are resolved one at a time in time order (`combat`
FR-009 to FR-013), each reading what the previous one wrote: a stagger moves
later enemy notes, a Miss rules out the finisher, a death removes notes and
opens their slots. Expressed as
separate Bevy systems over components, that order would rest on system ordering
constraints scattered across plugins, and a test would need a full `App` and
several `update()` calls to observe one note. The acceptance playthrough
(`basement-encounters` FR-004) needs to be checked beat for beat, which calls
for the rules to be deterministic and cheap to run.

## Decision

- The rules live in the `crypt-core` crate, which does not depend on Bevy, so
  the compiler enforces the boundary. Its `combat` module holds plain data
  types for the enemy row, the player, hand, piles, timeline and Groove. The
  execution has one entry point per slot: fire a card from hand on an open
  slot with its grade, spend an open slot as a Miss, or judge an enemy note
  with its grade or a Miss. Each returns `Vec<CombatEvent>`, a record of each
  thing that happened, in order: fired, finisher, parried, countered, damaged,
  blocked, staggered, died, room cleared, player died. Targeting is a field of
  the core, changed by a method.
- The core is deterministic. The only source of randomness is the deck shuffle,
  which uses an in-crate SplitMix64 generator seeded per room, with a
  Fisher–Yates shuffle. Tests set the seed or the draw order directly.
- Bevy is the shell around it. The conductor and the judging system turn time
  and keys into judged notes, one system hands them to the core, and the
  presentation systems play the resulting events as animations and sounds. UI
  entities mirror the core's state, and the core is the only source of truth
  for the rules.
- Timing is part of the core too: `encounter` schedules each round on the
  song's bars, reveals slots during the preview, and judges presses against
  the execution's slots, resolving each slot exactly once, `timing` grades and smooths song
  time, and `calibration` proposes offsets. Bevy hands them times and keys.
- Tests follow crypt-way §2. Rules are unit-tested against the core, the
  acceptance playthrough is a core test, and a headless-`App` test covers the
  wiring from key press to event.

## Consequences

- The order of a round is explicit in the timeline and can be read slot by
  slot against `combat` FR-009 to FR-013.
- Rule tests need no Bevy `App`, run in microseconds, and work with
  `cargo mutants`.
- Combat state is represented twice: once in the core and once in the entities
  that display it. Presentation must never write game state. A change that does
  is a defect.
- Features that need ECS-style composition, if they arrive, are reconsidered
  in a new ADR rather than added to the core on the side.
