---
type: Product Requirements Document
title: Drummer Starter Deck
description: The ten-card starter deck the Drummer fires in real time in the demo, with each card's effect, its downbeat rule and its Perfect bonus.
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
be basic hits and blocks. The rest should each teach one skill: landing on the
downbeat, hitting every enemy at once, and setting up the next hit. Every card
is one slot long and can be fired on any open slot (`combat` FR-007,
FR-009), so a card's value has to come from what it does and when it is fired,
not from the room it takes.

## Approach

The Drummer is the beginner's character, with a simple, steady deck built
around downbeats and big hits. The deck has ten cards in five designs. Each
design has an effect and a Perfect bonus, and Kick Drum also has a downbeat
rule.

## Requirements

- **FR-001** The starter deck holds exactly these cards:

  | Card         | Copies | Type   | Effect                                                                                     | Perfect bonus      |
  |--------------|--------|--------|--------------------------------------------------------------------------------------------|--------------------|
  | Stick Strike | 4      | Attack | Deal 4 damage to the target.                                                               | +2 damage          |
  | Guard Roll   | 3      | Skill  | Gain 4 block.                                                                              | +2 block           |
  | Kick Drum    | 1      | Attack | Fired on a downbeat: deal 7 damage to the target and stagger it. Otherwise: deal 3 damage. | +2 damage          |
  | Snare Roll   | 1      | Attack | Deal 2 damage to every enemy.                                                              | +1 damage on each  |
  | Drum Fill    | 1      | Skill  | Gain evade. Your next Attack this round deals +3 damage.                                   | +5 instead of +3   |

- **FR-002** **Kick Drum.** A downbeat is slot 1 or slot 5 (`combat`
  FR-004). A **staggered** enemy's notes still to come this round each move
  one slot later, the latest first. A note that would move past slot 8, or
  onto a slot that already holds a note, is removed instead. The stagger only
  happens if the target survives the damage.
- **FR-003** **Snare Roll.** It hits every living enemy once, airborne ones
  included (`basement-enemies` FR-001), so it ignores targeting.
- **FR-004** **Drum Fill.** The player gains evade (`combat` FR-015). The card
  also grants a **fill bonus**: the next Attack the player fires in the same
  round deals +3 damage, or +5 if Drum Fill fired Perfect. Against Snare Roll,
  the bonus applies to every enemy hit. The bonus is used up by that Attack
  even if it misses an airborne enemy, and expires unused at the end of the
  round. A second Drum Fill replaces the bonus instead of adding to it.
- **FR-005** Each card in hand shows its key, its name, an icon for its type,
  and its effect in one short line (`combat` FR-022).

## Non-Goals

- cards longer than one slot, and note patterns;
- upgraded versions of cards;
- any card outside this deck;
- deck editing in the demo.

## Success Metrics

- Every card's effect and Perfect bonus has a test, including the Kick Drum
  downbeat and off-beat branches, a stagger that pushes a note past the end of
  the round, a stagger that removes a note landing on an occupied slot, a
  Kick Drum that kills and so does not stagger, Snare Roll hitting an airborne
  Bat, and the fill bonus expiring at the end of a round.
- In playtests, most players fire Kick Drum on a downbeat at least once
  without being told to.

## Open Questions

- With cards reusable within a round, a hand with two Stick Strikes wastes a
  key. Should duplicates in hand be merged, or redrawn?
- Should Kick Drum's stagger be its main use, with players learning to push an
  enemy note past slot 8 to free the finisher?
