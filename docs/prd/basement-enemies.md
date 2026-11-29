---
type: Product Requirements Document
title: Basement Enemies
description: 'The Bat, Skeleton and Green Slime: their HP, their looping beat patterns and the telegraphs that show them.'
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

Enemies are what make the beat matter. Each enemy should loop a visible pattern
in time with the music, so a player can learn it, read it from its telegraph,
and answer it with the right card on the right beat. Each Basement enemy
teaches one rhythm skill: the Bat teaches waiting for an opening, the Skeleton
answering a wind-up on the downbeat, and the Green Slime counting the measure.

## Approach

Every enemy has an HP total and a pattern: a loop of steps, one step per action
beat. The pattern advances on every beat unless the enemy is staggered
(`drummer-starter-deck` FR-002). Count-in beats do not advance it. A room gives
each enemy its place in the row and its phase: which step of the loop it takes
on beat 1 (`basement-encounters`).

## Requirements

- **FR-001** **Bat**, 4 HP. A four-beat loop: **Fly**, **Fly**, **Swoop**,
  **Perch**.
  - Fly does nothing and leaves the Bat **airborne**.
  - Swoop deals 2 damage to the player and leaves the Bat on the ground.
  - Perch does nothing and leaves the Bat on the ground.

  The Bat starts each room airborne. While it is airborne, Attack cards played
  at it **miss**: they are played and go to the discard pile, but deal no
  damage and have no other effect on it. Snare Roll still hits it
  (`drummer-starter-deck` FR-003). Because the player acts before enemies on
  each beat, the Bat can be hit on the beat after a Swoop and the beat after a
  Perch. Its telegraph shows its next step and whether it is airborne now.
- **FR-002** **Skeleton**, 8 HP. A four-beat loop: **Rattle**, **Rattle**,
  **Raise**, **Strike**. Rattle and Raise do nothing. Strike deals 5 damage to
  the player. Its telegraph shows its next step and the number of beats until
  its next Strike. A Kick Drum on a downbeat staggers it, pushing the Strike
  back one beat.
- **FR-003** **Green Slime**, 6 HP. Its four-beat loop is tied to the measure:
  idle on beats 1 and 2, **wind-up** on beat 3, and **SPLAT** on beat 4. SPLAT
  deals 4 damage to the player. Its telegraph shows idle, wind-up or splat and
  the number of beats until the next SPLAT. If it is staggered it skips that
  beat's step, but its pattern stays tied to the measure.
- **FR-004** The damage an enemy deals and the damage it takes follow `combat`
  FR-009. An enemy at 0 HP is removed at once (`combat` FR-006).

## Non-Goals

- elites that mix two patterns, and bosses with phases;
- enemies that react to the player's Groove, hand or target;
- random enemy behaviour. Every pattern is fixed by the room, so a fight can be
  replayed exactly.

## Success Metrics

- Every enemy rule has a test, including: an Attack missing an airborne Bat
  and hitting it on the beat after a Swoop; a Skeleton Strike delayed by a
  stagger; a staggered Slime still splatting on beat 4 of the measure; and a
  SPLAT absorbed by block played earlier in the measure.
- In playtests, players avoid losing HP to at least half of SPLATs after their
  first room.
