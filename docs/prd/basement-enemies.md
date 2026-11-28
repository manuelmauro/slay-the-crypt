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
and answer it. Each Basement enemy teaches one rhythm skill: the Bat teaches
waiting, the Skeleton hitting on its off-phase, and the Green Slime counting
the measure.

## Approach

Every enemy has an HP total and a pattern: a loop of steps, one step per action
beat. The pattern advances on every beat, whether the step's action succeeded
or not. Count-in beats do not advance it. A room gives each enemy its starting
tile and its phase (`basement-encounters`).

## Requirements

- **FR-001** **Bat**, 4 HP. Its pattern is a looping list of directions given by
  the room. Each beat it moves one tile in the current direction. If the player
  is on that tile, the Bat stays put and deals 2 damage to the player instead.
  If the tile is off the grid or holds another enemy, the Bat stays put. Its
  telegraph is an arrow for the direction of its next move.
- **FR-002** **Skeleton**, 8 HP. A two-beat loop of **Step** then **Pause**. The
  room gives its phase: whether beat 1 is a Step or a Pause.
  - On a Step, if the Skeleton is adjacent to the player, it deals 4 damage to
    the player and does not move. Otherwise it moves one tile towards the
    player, along the axis with the greater distance to the player, choosing
    the vertical axis on a tie. If that tile is occupied, it tries the other
    axis, provided that also brings it closer. If neither works, it stays put.
  - On a Pause, it does nothing.
  - Its telegraph shows a footstep, an attack (when a Step would hit the player
    from where they stand now), or a pause.
- **FR-003** **Green Slime**, 6 HP. It never moves. Its four-beat loop is tied
  to the measure: idle on beats 1 and 2, **wind-up** on beat 3, and **SPLAT** on
  beat 4. SPLAT deals 3 damage to whatever unit stands on each of the four
  tiles adjacent to it, enemies included. Its telegraph shows idle, wind-up or
  splat. During wind-up the four splat tiles are also highlighted on the grid.
- **FR-004** The damage an enemy deals and the damage it takes follow `combat`
  FR-009. An enemy at 0 HP is removed at once (`combat` FR-006).

## Non-Goals

- elites that mix two patterns, and bosses with phases;
- enemies that react to the player's Groove, hand or selection;
- random enemy behaviour. Every pattern is fixed by the room, so a fight can be
  replayed exactly.

## Success Metrics

- Every enemy rule has a test, including: a Bat blocked by a wall and by
  another enemy, and a Bat moving into the player; a Skeleton's axis tie-break
  and its fallback to the other axis; a Skeleton Step while adjacent; and a
  SPLAT that hits an enemy as well as the player.
- In playtests, players avoid at least half of SPLATs after their first room.

## Open Questions

- SPLAT hitting enemies opens up luring tactics. Is that wanted in the zone
  that teaches the basics?
