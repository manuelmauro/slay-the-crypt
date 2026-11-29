---
type: Product Requirements Document
title: Drummer Starter Deck
description: The ten-card starter deck the Drummer composes with in the demo, with each card's length on the staff, its note pattern, its placement rule, its effect and its Perfect bonus.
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
be basic hits and blocks. The rest should each teach one composing skill:
landing on the downbeat, finding room for a long pattern, and setting up the
next hit. A stronger card should also be harder to play, so that the
performance never becomes a formality.

## Approach

The Drummer is the beginner's character, with a simple, steady deck built
around downbeats and big hits. The deck has ten cards in five designs. Each
design has a length on the staff, a note pattern, an effect and a Perfect
bonus. In the patterns below, `x` is a note and `.` is a rest, one character
per slot.

## Requirements

- **FR-001** The starter deck holds exactly these cards:

  | Card         | Copies | Type   | Length | Pattern | Placement rule      | Effect                                                                                                   | Perfect bonus      |
  |--------------|--------|--------|--------|---------|---------------------|----------------------------------------------------------------------------------------------------------|--------------------|
  | Stick Strike | 4      | Attack | 1      | `x`     | none                | Deal 4 damage to the target.                                                                             | +2 damage          |
  | Guard Roll   | 3      | Skill  | 2      | `x.`    | none                | Gain 4 block.                                                                                            | +2 block           |
  | Kick Drum    | 1      | Attack | 2      | `x.`    | starts on a beat    | Starting on the downbeat: deal 7 damage to the target and stagger it. Otherwise: deal 3 damage.          | +2 damage          |
  | Snare Roll   | 1      | Attack | 4      | `xxxx`  | none                | Deal 5 damage to every enemy.                                                                            | +2 damage on each  |
  | Drum Fill    | 1      | Skill  | 2      | `xx`    | none                | Gain evade. Your next Attack this measure deals +3 damage.                                               | +5 instead of +3   |

- **FR-002** **Kick Drum.** "Starts on a beat" means slot 1, 3, 5 or 7. A
  **staggered** enemy's remaining notes this measure each move one beat (two
  slots) later. A note that would move past slot 8, or onto a slot that already
  holds a note, is removed instead. The stagger only happens if the target
  survives the damage.
- **FR-003** **Snare Roll.** It hits every living enemy once, airborne ones
  included (`basement-enemies` FR-001). Its four notes are the hardest pattern
  in the deck to play cleanly.
- **FR-004** **Drum Fill.** The player gains evade (`combat` FR-015). The card
  also grants a **fill bonus**: the next Attack card the player resolves in the
  same measure deals +3 damage, or +5 if Drum Fill resolved Perfect. Against
  Snare Roll, the bonus applies to every enemy hit. The bonus is used up by
  that Attack even if it misses, and expires unused at the end of the measure.
  A second Drum Fill replaces the bonus instead of adding to it.
- **FR-005** Each card in hand shows its name, an icon for its type, its effect
  in one short line, its pattern, and its key. Placed on the staff, it shows
  its icon and pattern.

## Non-Goals

- upgraded versions of cards;
- any card outside this deck;
- deck editing in the demo.

## Success Metrics

- Every card's effect and Perfect bonus has a test, including the Kick Drum
  downbeat and off-beat branches, a stagger that pushes a note past the end of
  the measure, a stagger that removes a note landing on an occupied slot, a
  Kick Drum that kills and so does not stagger, Snare Roll hitting an airborne
  Bat, and the fill bonus expiring at the end of a measure.
- In playtests, most players place Kick Drum on the downbeat at least once
  without being told to.
- In playtests, Snare Roll's four notes are Missed noticeably more often than
  Stick Strike's one.

## Open Questions

- Should Kick Drum's stagger be its main use, with players learning to place a
  note where the enemy's pushed note would land to cancel it?
- Drum Fill does two jobs, defence and setup. Does that read clearly on one
  short line?
