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

Room 1 holds one of each enemy, and an ideal playthrough clears it in 11 beats
without losing HP. Room 2 holds two Skeletons offset by one beat, so that one of
them is always stepping. They are hard to hit safely one at a time, but a
Snare Roll catches both when they line up.

Both rooms are in **The Basement**, at 90 BPM in 4/4. Positions use the grid of
`combat` FR-001, and enemies act in the order listed.

## Requirements

- **FR-001** **Room 1**, base gold 10.

  ```
       A   B   C   D   E
   1   .   .   .   s   .
   2   .   .   .   .   .
   3   .   g   b   .   .
   4   .   .   .   .   .
   5   .   .   @   .   .
  ```

  | Order | Enemy       | Tile | Phase                                   |
  |-------|-------------|------|-----------------------------------------|
  | 1     | Bat         | C3   | directions ↓, ←, ↑, → (looping)         |
  | 2     | Skeleton    | D1   | beat 1 is a Step                        |
  | 3     | Green Slime | B3   | tied to the measure (`basement-enemies` FR-003) |

  The player starts on C5.
- **FR-002** **Room 2**, base gold 15.

  ```
       A   B   C   D   E
   1   .   s   .   s   .
   2   .   .   .   .   .
   3   .   .   .   .   .
   4   .   .   .   .   .
   5   .   .   @   .   .
  ```

  | Order | Enemy    | Tile | Phase              |
  |-------|----------|------|--------------------|
  | 1     | Skeleton | B1   | beat 1 is a Step   |
  | 2     | Skeleton | D1   | beat 1 is a Pause  |

  The player starts on C5.
- **FR-003** Normally the deck is shuffled (`demo` FR-004). Tests and the
  acceptance playthrough may instead fix the draw order.
- **FR-004** **Acceptance playthrough of room 1.** Draw order: Stick Strike,
  Stick Strike, Guard Roll, Kick Drum (the opening hand, slots 1 to 4), then
  Snare Roll, Drum Fill, Stick Strike, Guard Roll, Stick Strike, Guard Roll.
  The player starts with 30 HP. Selections happen between beats.

  | Beat | Input                                 | Grade   | Result                                                                                              |
  |------|---------------------------------------|---------|-----------------------------------------------------------------------------------------------------|
  | 1    | Space, nothing selected (Rest)        | Perfect | Bat C3→C4. Skeleton D1→D2. Slime idle.                                                              |
  | 2    | Stick Strike, ↑                       | Perfect | 6 damage: the Bat dies. Snare Roll is drawn. Skeleton pauses. Slime idle.                           |
  | 3    | Space (Rest)                          | Perfect | Skeleton D2→D3. Slime winds up.                                                                     |
  | 4    | → (nothing selected, so a move)       | Perfect | Player C5→D5. Skeleton pauses. SPLAT hits A3, C3, B2 and B4, all empty. Groove ×2.                  |
  | 5    | Space (Rest)                          | Perfect | Skeleton D3→D4, now adjacent above the player. Slime idle.                                          |
  | 6    | Stick Strike, ↑                       | Perfect | 6 damage: the Skeleton is at 2 HP. Drum Fill is drawn. Skeleton pauses.                             |
  | 7    | Guard Roll, Space                     | Perfect | 6 block. The Skeleton attacks for 4, all absorbed (block 2). Stick Strike is drawn. Slime winds up. |
  | 8    | Kick Drum, ↑                          | Good    | Not a downbeat: 3 damage, the Skeleton dies. Guard Roll is drawn. SPLAT hits nothing. Block expires. Groove ×3. |
  | 9    | Drum Fill, ←                          | Good    | Player D5→B5. Fill bonus +3. Stick Strike is drawn.                                                 |
  | 10   | Stick Strike selected, ↑              | Perfect | B4 is empty, so the player moves to B4. Stick Strike stays selected. Slime idle.                    |
  | 11   | ↑ (Stick Strike still selected)       | Perfect | 4 + 2 + 3 = 9 damage: the Slime dies. **Room cleared.**                                             |

  At the end: the room is cleared on beat 11, the player has 30 HP, Groove is
  ×3, and the player gains 30 gold. Clearing the room ends beat 11 before its
  Groove is settled (`combat` FR-006).

## Non-Goals

- generated rooms, and rooms beyond these two;
- room events, hazards and terrain.

## Success Metrics

- The FR-004 playthrough passes beat for beat as an automated test against the
  combat core, checking at every beat each unit's tile and HP, the player's
  block, the hand, the Groove tier and the streak.
- A playtester who knows the patterns can clear room 2 without losing HP.

## Open Questions

- Room 2's layout has not been playtested. Is it beatable without Snare Roll
  when the shuffle hides it?
