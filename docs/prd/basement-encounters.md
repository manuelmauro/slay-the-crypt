---
type: Product Requirements Document
title: Basement Encounters
description: 'The hand-authored rooms of the demo: the tutorial room, a Skeleton with an Echo Wisp, a room that combines the Bat, Skeleton and Slime, and the Bone Drummer boss.'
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

The demo needs a short sequence of rooms that introduces each enemy's skill
and then asks for them under pressure. The rooms are authored by hand, so that
a specific playthrough can be written down and checked note for note.

## Approach

Room 1 holds one of each enemy, and an ideal playthrough clears it in two
turns without losing HP. Room 2 holds a Skeleton that strikes on beat 3
and an Echo Wisp whose hit follows the player's first note, so the player
chooses where one of the two hits lands. A downbeat Kick Drum pushes the
Strike from slot 3 to slot 5, and a note already placed on slot 5 cancels it.
Room 3 brings the first room's three enemies back with their plans moved
together: the Skeleton strikes on the downbeat, which rules out a downbeat
Kick Drum while it lives, and the Slime's SPLAT comes on turn 1. The boss
room holds the Bone Drummer alone, which asks the player to play its call
back.

All rooms are in **The Basement**, in 4/4, room 1 at the chosen tempo and
each later room 10 BPM faster (`beat-and-timing` FR-001). Enemies stand in the row
of `combat` FR-001 in the order listed.

## Requirements

- **FR-001** **Room 1**, base gold 10.

  | Place | Enemy       | Plan on turn 1        |
  |-------|-------------|-----------------------|
  | 1     | Bat         | Swoop on slot 3       |
  | 2     | Skeleton    | Strike on slot 5      |
  | 3     | Green Slime | wind-up               |

  The Skeleton strikes on slot 5 every turn.
- **FR-002** **Room 2**, base gold 15.

  | Place | Enemy     | Plan                                  |
  |-------|-----------|---------------------------------------|
  | 1     | Skeleton  | Strike on slot 3                      |
  | 2     | Echo Wisp | Echo after the player's first note    |

- **FR-005** **Room 3**, base gold 20.

  | Place | Enemy       | Plan on turn 1        |
  |-------|-------------|-----------------------|
  | 1     | Skeleton    | Strike on slot 1      |
  | 2     | Bat         | Swoop on slot 6       |
  | 3     | Green Slime | SPLAT on slot 7       |

  The Skeleton strikes on slot 1 every turn.
- **FR-006** **The boss room**, base gold 30: the Bone Drummer alone
  (`basement-enemies` FR-006), starting with its first call, on slots 1
  and 3.
- **FR-003** Normally the deck is shuffled (`demo` FR-004). Tests and the
  acceptance playthrough may instead fix the draw order.
- **FR-004** **Acceptance playthrough of room 1.** Draw order: Kick Drum,
  Stick Strike, Stick Strike, Guard Roll, Drum Fill (turn 1's hand), then
  Stick Strike, Stick Strike, Guard Roll, Snare Roll, Guard Roll (turn 2's
  hand). The player starts with 30 HP.

  **Turn 1.** The staff holds the Bat's Swoop on slot 3 and the Skeleton's
  Strike on slot 5. The player places Kick Drum on slot 1 aimed at the
  Skeleton, Stick Strike on slot 4 aimed at the Bat, and Stick Strike on
  slot 7 aimed at the Skeleton. Guard Roll and Drum Fill stay in hand.

  | Slot | Note                     | Grade   | Result                                                                                                       |
  |------|--------------------------|---------|--------------------------------------------------------------------------------------------------------------|
  | 1    | Kick Drum                | Good    | On the downbeat: 7 damage, the Skeleton is at 1 HP and staggered. Its Strike moves to slot 7, which holds the player's note, so it is removed. |
  | 3    | Bat's Swoop, parried     | Perfect | No damage. The counter deals 2: the Bat is at 2 HP.                                                          |
  | 4    | Stick Strike             | Good    | Slot 4 is right after the Swoop, so the Bat is on the ground: 4 damage, it dies.                             |
  | 7    | Stick Strike             | Perfect | The last card, with every note clean: a finisher. 6 + 3 = 9 damage: the Skeleton dies.                        |

  At the end of the performance every note was clean, so Groove rises to ×2. The
  player has 30 HP. All five cards go to the discard pile.

  **Turn 2.** The Slime writes SPLAT on slot 7. The player places Stick Strike
  on slots 1 and 2, both aimed at the Slime.

  | Slot | Note         | Grade   | Result                                             |
  |------|--------------|---------|----------------------------------------------------|
  | 1    | Stick Strike | Good    | 4 + 1 for Groove ×2 = 5 damage: the Slime is at 1 HP. |
  | 2    | Stick Strike | Perfect | A finisher: 4 + 2 + 1 + 3 = 10 damage: the Slime dies. **Room cleared.** |

  At the end: the room is cleared on turn 2, the player has 30 HP, Groove is
  ×2, and the player gains 20 gold.

## Non-Goals

- generated rooms, and rooms beyond these four;
- room events, hazards and terrain.

## Success Metrics

- The FR-004 playthrough passes note for note as an automated test against the
  combat core, checking after every note each enemy's HP and remaining notes,
  the player's HP, block and evade, and which cards failed; and at the end of
  each turn
  the hand, the piles and the Groove tier.
- A playtester who knows the cards can clear room 2 without losing HP.
- Room 3 and the boss room each have a test of their enemies' turn-1 plans.
- Most playtesters who reach the Bone Drummer answer at least one call.

## Open Questions

- Room 2 has not been playtested. Two parries a turn may be too easy, or
  too much, without the right draw.
