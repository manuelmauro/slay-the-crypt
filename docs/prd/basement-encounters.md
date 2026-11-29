---
type: Product Requirements Document
title: Basement Encounters
description: 'The two hand-authored rooms of the demo: the tutorial room with one of each enemy, and the offset Skeleton pair.'
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: draft
owner: []
decisions:
  - content-as-rust-data
  - pure-beat-stepped-combat-core
---

# Basement Encounters

## Status

Draft

## Problem

The demo needs a short sequence of rooms that introduces each enemy's rhythm
skill and then asks for them under pressure. The rooms are authored by hand, so
that a specific playthrough can be written down and checked beat for beat.

## Approach

Room 1 holds one of each enemy, and an ideal playthrough clears it in 8 beats
without losing HP. Room 2 holds two Skeletons whose Strikes alternate every
two beats, so one is always winding up. Blocking both takes most of the hand,
but a Snare Roll hits both at once and a downbeat Kick Drum can push one
Strike back.

Both rooms are in **The Basement**, at 90 BPM in 4/4. Enemies stand in the row
of `combat` FR-001 in the order listed, and act in that order.

## Requirements

- **FR-001** **Room 1**, base gold 10.

  | Place | Enemy       | Phase: step on beat 1                           |
  |-------|-------------|-------------------------------------------------|
  | 1     | Bat         | the first Fly                                   |
  | 2     | Skeleton    | Strike                                          |
  | 3     | Green Slime | tied to the measure (`basement-enemies` FR-003) |

- **FR-002** **Room 2**, base gold 15.

  | Place | Enemy    | Phase: step on beat 1 |
  |-------|----------|-----------------------|
  | 1     | Skeleton | the first Rattle      |
  | 2     | Skeleton | Raise                 |

  The first Skeleton strikes on beats 4, 8, 12…, the second on beats 2, 6,
  10….
- **FR-003** Normally the deck is shuffled (`demo` FR-004). Tests and the
  acceptance playthrough may instead fix the draw order.
- **FR-004** **Acceptance playthrough of room 1.** Draw order: Kick Drum, Drum
  Fill, Guard Roll, Stick Strike (the opening hand, slots 1 to 4), then Stick
  Strike, Guard Roll, Stick Strike, Snare Roll, Guard Roll, Stick Strike. The
  player starts with 30 HP. Targeting happens between beats. At the start the
  target is the Bat.

  | Beat | Target change | Input                | Grade   | Result                                                                                                                                                  |
  |------|---------------|----------------------|---------|---------------------------------------------------------------------------------------------------------------------------------------------------------|
  | 1    | → Skeleton    | 1, Kick Drum         | Good    | Downbeat: 7 damage, the Skeleton is at 1 HP and staggered, so its Strike waits. Stick Strike is drawn into slot 1. Bat flies. Slime idle.                 |
  | 2    |               | 2, Drum Fill         | Perfect | Evade, fill bonus +5. Guard Roll is drawn into slot 2. Bat flies. The Skeleton strikes for 5, prevented by evade. Slime idle.                             |
  | 3    |               | 2, Guard Roll        | Perfect | 6 block. Stick Strike is drawn into slot 2. The Bat swoops for 2, absorbed (block 4), and lands. Skeleton rattles. Slime winds up.                        |
  | 4    | → Slime       | 1, Stick Strike      | Good    | 4 + 5 = 9 damage: the Slime dies before its SPLAT. The target moves to the Skeleton. Snare Roll is drawn into slot 1. Bat perches. Skeleton rattles. Block expires. Groove ×2. |
  | 5    |               | 2, Stick Strike      | Good    | 4 damage: the Skeleton dies. The target moves to the Bat. Guard Roll is drawn into slot 2. The Bat flies.                                                |
  | 6    |               | Space (Rest)         | Perfect | The Bat is airborne, so the player waits. The Bat flies.                                                                                                |
  | 7    |               | 2, Guard Roll        | Good    | 4 block. Stick Strike is drawn into slot 2. The Bat swoops for 2, absorbed (block 2), and lands.                                                         |
  | 8    |               | 2, Stick Strike      | Perfect | The Bat is on the ground: 6 damage, it dies. **Room cleared.**                                                                                          |

  At the end: the room is cleared on beat 8, the player has 30 HP, Groove is
  ×2 with a streak of 3, and the player gains 20 gold. Clearing the room ends
  beat 8 before its Groove is settled (`combat` FR-006).

## Non-Goals

- generated rooms, and rooms beyond these two;
- room events, hazards and terrain.

## Success Metrics

- The FR-004 playthrough passes beat for beat as an automated test against the
  combat core, checking at every beat each enemy's HP, pattern step and state,
  the target, the player's HP, block and evade, the hand, the Groove tier and
  the streak.
- A playtester who knows the patterns can clear room 2 without losing HP.

## Open Questions

- Room 2 has not been playtested. Is it beatable without losing HP when the
  shuffle hides Snare Roll?
