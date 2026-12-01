---
type: Product Requirements Document
title: Drummer Starter Deck
description: The ten-card starter deck the Drummer begins every run with, and the four positional cards that join the reward pool, with each card's length on the staff, its note pattern, its placement rule, its effect and its Perfect bonus.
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

Composing must also be a puzzle, not a formality: if every card is just "fill
a free slot", the player only has to avoid the enemies' notes. So some cards
care where they sit: on an even beat, right before another card, after a
silence, or right before an enemy note. Each asks "where does this go?".

## Approach

The Drummer is the beginner's character, with a simple, steady deck built
around downbeats and big hits: ten cards in five designs. Four more designs
are **positional**, whose value depends on what is around them; they are
earned during the run from the reward pool (`card-rewards` FR-002). Each
design has a length on the staff, a note pattern, an effect and a Perfect
bonus. In the patterns below, `x` is a note and `.` is a rest, one character
per slot.

## Requirements

- **FR-001** The starter deck holds exactly these cards, and the positional
  cards below them are in the reward pool:

  | Card         | Copies | Type   | Length | Pattern | Placement rule        | Effect                                                                                                   | Perfect bonus      |
  |--------------|--------|--------|--------|---------|-----------------------|----------------------------------------------------------------------------------------------------------|--------------------|
  | Stick Strike | 4      | Attack | 1      | `x`     | none                  | Deal 4 damage to the target.                                                                             | +2 damage          |
  | Guard Roll   | 3      | Skill  | 2      | `x.`    | none                  | Gain 4 block.                                                                                            | +2 block           |
  | Kick Drum    | 1      | Attack | 2      | `x.`    | starts on an odd beat | Starting on the downbeat: deal 7 damage to the target and stagger it. Otherwise: deal 3 damage.          | +2 damage          |
  | Snare Roll   | 1      | Attack | 4      | `xxxx`  | none                  | Deal 5 damage to every enemy.                                                                            | +2 damage on each  |
  | Drum Fill    | 1      | Skill  | 2      | `xx`    | none                  | Gain evade. Your next Attack this turn deals +3 damage.                                                  | +5 instead of +3   |
  | Rimshot      | pool   | Attack | 1      | `x`     | on an even beat       | Deal 6 damage to the target.                                                                             | +3 damage          |
  | Ghost Note   | pool   | Skill  | 1      | `x`     | none                  | The card starting on the next slot gains +2 damage or block.                                             | +4 instead of +2   |
  | Breath       | pool   | Attack | 1      | `x`     | none                  | Deal 2 damage to the target, +2 for each empty slot right before it.                                     | +2 damage          |
  | Cymbal Choke | pool   | Skill  | 1      | `x`     | before an enemy note  | Remove the enemy note on the next slot.                                                                 | Its enemy also takes that note's damage |

- **FR-002** **Kick Drum.** "Starts on an odd beat" means slot 1, 3, 5 or 7.
  A **staggered** enemy's remaining notes this turn each move two slots (two
  beats) later. A note that would move past slot 8, or onto a slot that already
  holds a note, is removed instead. The stagger only happens if the target
  survives the damage.
- **FR-003** **Snare Roll.** It hits every living enemy once, airborne ones
  included (`basement-enemies` FR-001). Its four notes are the hardest pattern
  in the deck to play cleanly.
- **FR-004** **Drum Fill.** The player gains evade (`combat` FR-015). The card
  also grants a **fill bonus**: the next Attack card the player resolves in the
  same turn deals +3 damage, or +5 if Drum Fill resolved Perfect. Against
  Snare Roll, the bonus applies to every enemy hit. The bonus is used up by
  that Attack even if it misses, and expires unused at the end of the turn.
  A second Drum Fill replaces the bonus instead of adding to it.
- **FR-006** **Rimshot.** "On an even beat" means slot 2, 4, 6 or 8.
- **FR-007** **Ghost Note.** When it resolves, the card placed starting on the
  very next slot gets a **ghost bonus** of +2, or +4 if Ghost Note resolved
  Perfect: an Attack deals that much more to each enemy it hits, and Guard
  Roll or any other card that gains block gains that much more block. It does
  nothing for any other card, nothing
  if no card starts on the next slot, and nothing if Ghost Note fails. If the
  card it boosts fails, the bonus is lost.
- **FR-008** **Breath.** When it resolves, it counts the **empty** slots right
  before it, back to the nearest slot that holds a note (the player's or an
  enemy's) or to the start of the staff. A rest of a placed card is empty, and
  so is a slot whose enemy note was removed or moved away. Each empty slot adds
  2 damage.
- **FR-009** **Cymbal Choke.** It can only be placed on the slot right before
  an enemy note. When it resolves, if that slot still holds an enemy note that
  has not been judged, the note is removed and never happens, even one that
  cannot be parried. If Cymbal Choke resolved Perfect, the note's enemy also
  takes the note's damage. If the note has moved or gone, Cymbal Choke does
  nothing.
- **FR-005** Each card in hand shows its name, an icon for its type, its effect
  in one short line, its pattern, and its key, framed by a border in its
  colour (`combat` FR-024). Placed on the staff, it shows its icon and
  pattern.

## Non-Goals

- upgraded versions of cards;
- any card outside this deck and the reward pool (`card-rewards`);
- deck editing in the demo.

## Success Metrics

- Every card's effect and Perfect bonus has a test, including the Kick Drum
  branches on and off the downbeat, a stagger that pushes a note past the end
  of the staff, a stagger that removes a note landing on an occupied slot, a
  Kick Drum that kills and so does not stagger, Snare Roll hitting an airborne
  Bat, and the fill bonus expiring at the end of a turn.
- In playtests, most players place Kick Drum on the downbeat at least once
  without being told to.
- Each positional card has a paired test: same turn, one card moved by one
  slot, opposite outcome.
- Asked after a run, most playtesters say they moved a card because of where
  it was, not just to fit it.
- In playtests, Snare Roll's four notes are Missed noticeably more often than
  Stick Strike's one.

## Open Questions

- Should Kick Drum's stagger be its main use, with players learning to place a
  note where the enemy's pushed note would land to cancel it?
- Drum Fill does two jobs, defence and setup. Does that read clearly on one
  short line?
