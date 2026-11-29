---
type: Product Requirements Document
title: Combat Rules
description: 'Card combat against a row of enemies, resolved one beat at a time: playing cards on the beat, targeting, action order, hand and reshuffle, damage, block and evade, Groove, victory and defeat.'
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: draft
owner: []
decisions:
  - pure-beat-stepped-combat-core
  - content-as-rust-data
---

# Combat Rules

## Status

Draft

## Problem

A fight has to be a sequence of beats with no ambiguity about what happens on
each one. The player gets one action per beat, enemies follow visible
patterns, and the outcome depends on which cards the player chose and how
accurately they timed them. Every rule below is specific enough that two
implementations would agree beat for beat, and the acceptance playthrough
(`basement-encounters` FR-004) is the test of that.

The fight is a card game first. An earlier draft put the player and enemies on
a 5×5 grid with movement and reach. It played too much like a grid-based
rhythm dungeon crawler, so space has been removed: the only decisions are
which card to play, at whom, and on which beat.

## Approach

The player faces a row of enemies, each showing what it will do and when. On
every beat the player plays one card from a four-card hand by pressing its
key on the beat, or passes. Choosing a target is free and never judged. On
each beat the player's action resolves first, then every enemy acts. The hand
is fed by a draw pile, and refilling the pile costs a beat. **Groove** rewards
an unbroken run of clean beats and is lost by taking damage.

## Requirements

### Enemies and the player

- **FR-001** The enemies stand in a **row** of up to three places, in the
  order the room lists them, from left to right. When an enemy is removed, the
  others keep their order and the row closes up. There is no board: the player
  and the enemies have no position other than this order, and nothing moves.
- **FR-002** The player has 30 maximum HP, and starts each room with the HP
  given in `demo` FR-004. Every HP value is a whole number and never goes
  below 0.

### Hand

- **FR-003** The hand has four slots, keyed **1** to **4**. Each slot holds at
  most one card.
- **FR-004** At the start of a room, the deck is shuffled into the draw pile,
  the discard pile is empty, and slots 1 to 4 are filled in that order from the
  top of the draw pile.

### Targeting

- **FR-005** Exactly one living enemy is the **target**. At the start of a room
  it is the leftmost enemy. **Left** and **Right** move the target to the next
  living enemy in that direction; at either end of the row they do nothing.
  When the target is removed, the target becomes the nearest living enemy to
  its right, or failing that, to its left. Targeting works at any time during a
  room except while paused, including during a count-in and a charge. It is not
  an action and is never judged.

### Resolving a beat

- **FR-006** A beat resolves in this order:
  1. The player's action resolves according to the beat's input and grade
     (FR-007). A Miss means no action.
  2. Any empty slots are refilled (FR-008).
  3. Each living enemy acts once, in row order (`basement-enemies`).
  4. If this beat is the fourth of its measure, all block and evade expire, and
     so does an unused fill bonus (FR-011).
  5. The Groove for the beat is settled (FR-012).

  An enemy that reaches 0 HP is removed at once and does not act. The room is
  **cleared** as soon as no enemy remains, and the beat stops resolving at that
  point. If the player reaches 0 HP, the run ends at once (`demo` FR-007).
- **FR-007** **Player actions.**
  - **A slot key (1–4)** plays the card in that slot. An Attack is played at
    the target. A Charge card begins its charge instead (FR-014). If the slot is
    empty, or this is a reshuffle beat (FR-008), the key is a Rest.
  - **Space** is a **Rest**: nothing happens.

  Every one of these is a valid action, not a Miss.
- **FR-008** **Playing a card and drawing.** A played card goes to the discard
  pile and its slot becomes empty. Empty slots are refilled in slot order from
  the top of the draw pile. If an empty slot cannot be filled because the draw
  pile is empty, the **next beat is a reshuffle beat**. On a reshuffle beat no
  card can be played and no charge can begin: every action input is a Rest.
  When the reshuffle beat resolves, after step 1 of FR-006, the discard pile is
  shuffled to form the new draw pile and the empty slots are refilled in slot
  order. A reshuffle beat with no input is a Miss.

### Damage, block, evade and Groove

- **FR-009** **Damage to the player** is applied in this order. If the player
  has **evade**, it is used up and prevents all of that damage. Otherwise the
  damage first reduces the player's block, and whatever block does not absorb
  reduces their HP. The player **loses HP** only when that remainder is greater
  than 0. **Damage to an enemy** reduces its HP. Enemies have no block.
- **FR-010** A card's **Perfect bonus** applies only when the beat that plays
  it is graded Perfect. For a charge, that is the release beat. All damage
  modifiers add up.
- **FR-011** Block gained adds to the player's current block. The player has
  evade or not; gaining it again does not stack. At step 4 of FR-006 on the
  fourth beat of every measure, all block and evade expire, and so does an
  unused fill bonus (`drummer-starter-deck` FR-004).
- **FR-012** **Groove** has a tier from ×1 to ×4 and a streak counter from 0 to
  3. Both start each room at ×1 and 0. Each beat is settled as follows:
  - A beat is **clean** when its input was graded Perfect or Good. This
    includes Rests and reshuffle beats. Beats held during a charge are clean
    too (FR-014).
  - On a clean beat the streak counter increases by 1. When it reaches 4, the
    tier rises by one, capped at ×4, and the counter returns to 0.
  - On a Miss, the tier falls by one (never below ×1) and the counter returns
    to 0.
  - If the player lost HP at any point during the beat, the tier becomes ×1 and
    the counter 0. This overrides the two rules above. Damage that block or
    evade absorbs completely is not HP loss.
- **FR-013** **Gold.** When a room is cleared, the player gains the room's base
  gold multiplied by the Groove tier at the moment the last enemy was removed.

### Charge

- **FR-014** A **Charge** card is played over three consecutive beats. Call
  them *c*, *c*+1 and *c*+2.
  - On beat *c*, the player presses the card's slot key. The press is judged as
    usual, and this beat's grade counts for Groove only. The player must keep
    that key held from then on.
  - Beat *c*+1 resolves on its own, at the time of the beat, as a clean beat
    with no action, as long as the key is still held.
  - On beat *c*+2, the player releases the key. The release is that beat's
    input and is judged against its window. If it is Perfect or Good, the card
    is played.
  - If the key is released at any other moment, the release is judged under
    `beat-and-timing` FR-008. The charge is lost, the beat it falls on is a
    Miss, and the card goes to the discard pile unplayed.
  - Throughout the charge, other action inputs are ignored. Targeting still
    works. Enemies act on every beat as usual.

### Telegraphs

- **FR-015** Every enemy shows a **telegraph**: the action it will take on the
  next beat, with the damage it would deal if that action deals damage, and
  the number of beats until its next damaging action (1 meaning the next beat).
  The telegraph also shows the enemy's state when one applies (airborne,
  staggered). It is updated after every beat resolves, and also during a
  count-in for beat 1. When the next action would damage the player, the
  telegraph is marked with a warning.

### Interface

- **FR-016** The target is highlighted. Each enemy shows its HP. A card that
  cannot be played right now (for example during a reshuffle beat) is shown
  dimmed. The player's HP, block and evade are shown together.

## Non-Goals

- a board, positions, movement, reach and areas. They were tried and made the
  game feel like a grid-based rhythm crawler instead of a card game;
- a separate step to select a card before playing it. The slot key on the beat
  is the whole input;
- enemy block, enemy buffs, and status effects other than stagger and
  airborne;
- cards that cost anything other than the beat;
- discarding cards by hand, and hands larger than four.

## Success Metrics

- Each FR has a test that discriminates it (crypt-way §2). FR-005, FR-006,
  FR-008, FR-009, FR-012 and FR-014 each have a paired test: same fight, one
  variable changed, opposite outcome.
- The acceptance playthrough of `basement-encounters` FR-004 passes.
- `cargo mutants` leaves no surviving mutants in the combat core.
- In playtests, players can say when their card will hit without being told.

## Open Questions

- With one card per beat, every beat is a full turn. Would some cards feel
  better costing two beats, as a bigger, slower play?
- An Attack at an airborne Bat is wasted (`basement-enemies` FR-001). Should
  the game refuse the play instead, keeping the card?
- Should a lost charge keep Snare Roll in hand instead of discarding it?
