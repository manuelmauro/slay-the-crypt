---
type: Product Requirements Document
title: Basement Encounters
description: 'The two hand-authored rooms of the demo: the tutorial room with one of each enemy, and the Skeleton pair that strike on every even beat.'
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
a specific playthrough can be written down and checked beat for beat.

## Approach

Room 1 holds one of each enemy, and an ideal playthrough clears it in two
rounds without losing HP. Room 2 holds two Skeletons that between them strike
on every even slot, so each round the player must parry or block four times,
and every open slot is on an odd beat. A downbeat Kick Drum on slot 5, with the
second Skeleton focused, pushes its Strike past slot 8 and frees the finisher.

Both rooms are in **The Basement**, in 4/4 at the chosen tempo
(`beat-and-timing` FR-001). Enemies stand in the row of `combat` FR-001 in the
order listed.

## Requirements

- **FR-001** **Room 1**, base gold 10.

  | Place | Enemy       | Round 1                |
  |-------|-------------|------------------------|
  | 1     | Bat         | Swoops on slots 2 and 6 |
  | 2     | Skeleton    | Strikes on slots 4 and 8 |
  | 3     | Green Slime | wind-up                |

  The Skeleton strikes on slots 4 and 8 every round.
- **FR-002** **Room 2**, base gold 15.

  | Place | Enemy    | Strikes on     |
  |-------|----------|----------------|
  | 1     | Skeleton | slots 2 and 6  |
  | 2     | Skeleton | slots 4 and 8  |

- **FR-003** Normally the deck is shuffled (`demo` FR-004). Tests and the
  acceptance playthrough may instead fix the draw order.
- **FR-004** **Acceptance playthrough of room 1.** Draw order: Kick Drum,
  Stick Strike, Guard Roll, Drum Fill (round 1's hand, on D, F, J and K), then
  Stick Strike, Snare Roll, Stick Strike, Guard Roll (round 2's hand). The
  player starts with 30 HP and never focuses an enemy.

  **Round 1.** The preview reveals the Bat's Swoops on slots 2 and 6 and the
  Skeleton's Strikes on slots 4 and 8. Slots 1, 3, 5 and 7 are open.

  | Slot | Press                 | Grade   | Result                                                                                                              |
  |------|-----------------------|---------|---------------------------------------------------------------------------------------------------------------------|
  | 1    | D: Kick Drum          | Good    | The Bat is airborne, so it hits the Skeleton. A downbeat: 7 damage, the Skeleton is at 7 HP and staggered. Its Strike on 8 moves past the end and is removed; its Strike on 4 moves to 5. |
  | 2    | Space: Bat's Swoop    | Perfect | No damage. The counter deals 2: the Bat is at 4 HP.                                                                 |
  | 3    | F: Stick Strike       | Good    | Slot 3 is right after the Swoop, so the Bat is on the ground and is the target: 4 damage, it dies. Its Swoop on 6 is removed. |
  | 4    | K: Drum Fill          | Perfect | Slot 4 is open since the stagger. Evade, and a fill bonus of +5.                                                     |
  | 5    | Space: Skeleton's Strike | Good | Halved to 2, then prevented by the evade. The player has 30 HP.                                                    |
  | 6    | F: Stick Strike       | Perfect | Slot 6 is open since the Bat died. 4 + 2 + 5 = 11 damage: the Skeleton dies.                                          |
  | 7    | F: Stick Strike       | Good    | 4 damage: the Slime is at 16 HP.                                                                                     |
  | 8    | D: Kick Drum          | Perfect | Not a downbeat: 3 + 2. Every note so far was clean, so it is a finisher: + 3 = 8 damage. The Slime is at 8 HP.        |

  At the end of the round every judged note was clean and the player lost no
  HP, so Groove rises to ×2. The four cards go to the discard pile.

  **Round 2.** The preview reveals the Slime's SPLAT on slot 7. Every other
  slot is open.

  | Slot | Press            | Grade   | Result                                                       |
  |------|------------------|---------|--------------------------------------------------------------|
  | 1    | D: Stick Strike  | Good    | 4 + 1 for Groove ×2 = 5 damage: the Slime is at 3 HP.        |
  | 2    | F: Snare Roll    | Perfect | 2 + 1 + 1 = 4 damage: the Slime dies. **Room cleared.**      |

  At the end: the room is cleared in round 2, the player has 30 HP, Groove is
  ×2, and the player gains 20 gold.

## Non-Goals

- generated rooms, and rooms beyond these two;
- room events, hazards and terrain.

## Success Metrics

- The FR-004 playthrough passes beat for beat as an automated test against the
  combat core, checking after every slot each enemy's HP and remaining notes,
  the player's HP, block and evade, and the open slots; and at the end of each
  round the hand, the piles and the Groove tier.
- A playtester who knows the cards can clear room 2 without losing HP.

## Open Questions

- Room 2 asks for four answers a round. Is that too much alongside the card
  keys, before the player has learnt them in room 1?
