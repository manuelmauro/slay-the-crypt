---
type: Product Requirements Document
title: Basement Enemies
description: 'The Bat, Skeleton and Green Slime: their HP, the notes each writes on the timeline every round, and how each reacts to the player''s cards.'
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: draft
owner: []
decisions:
  - content-as-rust-data
---

# Basement Enemies

## Status

Draft

## Problem

Enemies are what make the preview worth reading and the execution a test.
Each enemy writes its notes on the timeline at the start of a round, the
preview reveals them, and the player answers them live. Each enemy also reacts
to the player's cards in one way, so the answer is not just "fire the best card
on every open slot". Each Basement enemy teaches one skill: the Bat teaches
hitting in its opening, the Skeleton parrying and the downbeat Kick, and the
Green Slime blocking what cannot be parried.

## Approach

Every enemy has an HP total and a **plan**: a looping list of rounds, each
listing the notes it writes on the timeline for that round. The plan advances
one step per round. A room gives each enemy its place in the row, its phase
(which step of the plan it uses in round 1), and for the Skeleton its slots
(`basement-encounters`). Enemy notes are judged and resolved as `combat`
FR-011 describes.

## Requirements

- **FR-001** **Bat**, 6 HP. Its plan alternates two rounds: **Swoops** on
  slots 2 and 6, then Swoops on slots 1 and 5. A Swoop deals 2 damage and can
  be parried.
  - The Bat is **airborne** throughout the round, except on the slot right
    after each of its Swoops. An Attack that hits it while it is airborne
    **misses**: it deals no damage and has no other effect on it. Automatic
    targeting skips an airborne Bat (`combat` FR-010), and Snare Roll still
    hits it (`drummer-starter-deck` FR-003).
  - A counter from a Perfect parry always hits it.
  - A Swoop that is removed or moved by a stagger moves its opening with it.
- **FR-002** **Skeleton**, 14 HP. Every round it writes a **Strike** on each of
  the two slots the room gives it. A Strike deals 5 damage and can be parried.
  A downbeat Kick Drum staggers it, which can push a Strike past slot 8
  (`drummer-starter-deck` FR-002).
- **FR-003** **Green Slime**, 20 HP. Its plan alternates two rounds: a
  **wind-up** with no notes, then **SPLAT** on slot 7. SPLAT deals 4 damage and
  **cannot be parried**. It is not judged: it lands at its slot's time, Space
  does nothing on it, and it does not count for Groove. Block and evade still
  work against it.
- **FR-004** The damage an enemy deals and the damage it takes follow `combat`
  FR-015. An enemy at 0 HP is removed at once, with its remaining notes
  (`combat` FR-012).
- **FR-005** While the preview reveals its notes, each enemy note plays a
  short sound for its enemy on its beat of the preview, so the player hears
  the pattern they will answer.

## Non-Goals

- elites that mix two plans, and bosses with phases;
- enemies that rewrite their notes in response to the player's cards;
- random enemy behaviour. Every plan is fixed by the room, so a fight can be
  replayed exactly.

## Success Metrics

- Every enemy rule has a test, including: an Attack that misses a focused
  airborne Bat and one that lands in its opening; automatic targeting skipping
  an airborne Bat; a counter on an airborne Bat; a Skeleton Strike pushed past
  slot 8 by a stagger; and a SPLAT that a parry cannot reduce but block can.
- In playtests, players hit the Bat in its opening by their second room.

## Open Questions

- Should the Skeleton's Strikes move between rounds, so its slots are not the
  same every round?
- Is one slot of opening per Swoop enough to hit the Bat at 90 BPM?
