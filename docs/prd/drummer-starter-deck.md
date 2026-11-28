---
type: Product Requirements Document
title: Drummer Starter Deck
description: The ten-card starter deck the Drummer plays in the demo, with exact effects and Perfect bonuses.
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

# Drummer Starter Deck

## Status

Draft

## Problem

The demo needs one starter deck that teaches the core loop. Most of it should
be basic hits and blocks, plus one card for each rhythm skill the demo wants
to teach: counting the measure, committing to a charge, and setting up a hit.

## Approach

The Drummer is the beginner's character, with a simple, steady deck built
around downbeats and big hits. The deck has ten cards in five designs. Each
design has one exact effect and one Perfect bonus.

## Requirements

- **FR-001** The starter deck holds exactly these cards:

  | Card         | Copies | Type                  | Effect                                                                                                         | Perfect bonus     |
  |--------------|--------|-----------------------|----------------------------------------------------------------------------------------------------------------|-------------------|
  | Stick Strike | 4      | Attack, reach 1       | Deal 4 damage to the target.                                                                                   | +2 damage         |
  | Guard Roll   | 3      | Skill                 | Gain 4 block.                                                                                                  | +2 block          |
  | Kick Drum    | 1      | Attack, reach 1       | On a downbeat: deal 7 damage to the target and push it 1 tile. On any other beat: deal 3 damage to the target. | +2 damage         |
  | Snare Roll   | 1      | Attack, Charge        | Deal 5 damage to each enemy in the 3 tiles in front of you.                                                    | +2 damage on each |
  | Drum Fill    | 1      | Move                  | Dash 2 tiles. Your next Attack this measure deals +3 damage.                                                   | +5 instead of +3  |

- **FR-002** **Kick Drum.** Whether it is a downbeat depends on the beat that
  plays the card (`beat-and-timing` FR-002). The push moves the target one tile
  further in the direction of the attack. If that tile is off the grid or
  occupied, the target does not move and takes no extra damage. The push only
  happens if the target survives the damage.
- **FR-003** **Snare Roll.** "In front of you" means three tiles: the tile
  adjacent in the charge's direction *d*, and the two tiles beside that one,
  perpendicular to *d*. For example, a player on C3 facing up hits B2, C2 and
  D2. Tiles off the grid are skipped, and each enemy hit takes the damage once.
  The charge rules are `combat` FR-014.
- **FR-004** **Drum Fill.** The player moves one tile in direction *d* up to
  two times, stopping before the first tile that is off the grid or occupied.
  The card is played even if the player cannot move at all. It grants a
  **fill bonus**: the next Attack card the player plays in the same measure
  deals +3 damage, or +5 if Drum Fill was graded Perfect. Against Snare Roll,
  the bonus applies to every enemy hit. The bonus is used up by that Attack,
  and expires unused at the end of the measure. A second Drum Fill replaces the
  bonus instead of adding to it.
- **FR-005** Each card shows its name, an icon for its type, its effect in one
  short line, and its key while it is in the hand.

## Non-Goals

- upgraded versions of cards;
- any card outside this deck;
- deck editing in the demo.

## Success Metrics

- Every card's effect and Perfect bonus has a test, including the Kick Drum
  downbeat and off-beat branches, a push into a blocked tile, Snare Roll at the
  edge of the grid, and the fill bonus expiring at the end of a measure.
- In playtests, most players use Kick Drum on a downbeat at least once without
  being told to.

## Open Questions

- Snare Roll's 3-tile shape matters most in room 2. Does it see play anywhere
  else, or does it need a cheaper charge?
