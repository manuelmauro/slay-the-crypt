---
type: Product Requirements Document
title: Combat Rules
description: 'Grid combat resolved one beat at a time: controls, action order, hand and reshuffle, damage and block, Groove, victory and defeat.'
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
patterns, and the outcome depends on what the player chose and how accurately
they timed it. Every rule below is specific enough that two implementations
would agree beat for beat, and the acceptance playthrough
(`basement-encounters` FR-004) is the test of that.

## Approach

Combat takes place on a small grid you can read at a glance. Selecting a card
is free. Playing it costs the beat. On each beat the player's action resolves
first, then every enemy acts. Cards come from a four-slot hand fed by a draw
pile, and refilling the pile costs a beat. **Groove** rewards an unbroken run of
clean beats and is lost by taking damage.

## Requirements

### Board and units

- **FR-001** The board is a 5×5 grid. Columns are **A** to **E** from left to
  right, and rows **1** to **5** from top to bottom. **Up** is towards row 1.
  Each tile holds at most one **unit** (the player or an enemy). No unit can
  leave the grid. Two tiles are **adjacent** when they share an edge, so
  diagonals are not adjacent.
- **FR-002** The player has 30 maximum HP, and starts each room with the HP
  given in `demo` FR-004. Every unit's HP is a whole number and never goes
  below 0.

### Hand

- **FR-003** The hand has four slots, keyed **1** to **4**. Each slot holds at
  most one card.
- **FR-004** At the start of a room, the deck is shuffled into the draw pile,
  the discard pile is empty, and slots 1 to 4 are filled in that order from the
  top of the draw pile.
- **FR-005** Pressing a slot's key **selects** its card, at any time except
  during a charge (FR-014): during a count-in, between beats, or inside a
  window. Pressing the key of the selected slot again deselects it. Pressing
  the key of an empty slot does nothing. Selection is not an action and is
  never judged.

### Resolving a beat

- **FR-006** A beat resolves in this order:
  1. The player's action resolves according to the beat's input and grade
     (FR-007). A Miss means no action.
  2. Any empty slots are refilled (FR-008).
  3. Each living enemy acts once, in the order the room lists them
     (`basement-enemies`).
  4. If this beat is the fourth of its measure, all block expires (FR-011).
  5. The Groove for the beat is settled (FR-012).

  An enemy that reaches 0 HP is removed at once and does not act. The room is
  **cleared** as soon as no enemy remains, and the beat stops resolving at that
  point. If the player reaches 0 HP, the run ends at once (`demo` FR-007).
- **FR-007** **Player actions.** Call the selected card *S*:
  - **Arrow key in direction *d*:**
    - *S* is an **Attack** with reach: if an enemy stands on the adjacent tile
      in direction *d*, *S* is played at that enemy. Otherwise the player moves
      (below) and *S* stays selected.
    - *S* is a **Move** card: *S* is played in direction *d*.
    - *S* is a **Charge** card: the charge begins, facing *d* (FR-014).
    - *S* is a **Skill**, or no card is selected: the player moves.
  - **Space:**
    - *S* is a **Skill**: *S* is played.
    - Otherwise: **Rest**. Nothing happens, and *S* stays selected.

  To **move**, the player steps one tile in direction *d*. If that tile is off
  the grid or occupied, the player stays put. Either way it is a valid action,
  not a Miss.
- **FR-008** **Playing a card and drawing.** A played card goes to the discard
  pile, its slot becomes empty, and nothing is selected afterwards. Empty slots
  are refilled in slot order from the top of the draw pile. If an empty slot
  cannot be filled because the draw pile is empty, the **next beat is a
  reshuffle beat**. On a reshuffle beat:
  - an arrow key moves the player, whatever is selected;
  - Space is a Rest;
  - no card can be played and no charge can begin.

  When the reshuffle beat resolves, after step 1 of FR-006, the discard pile is
  shuffled to form the new draw pile and the empty slots are refilled in slot
  order. A reshuffle beat with no input is a Miss.

### Damage, block and Groove

- **FR-009** **Damage** to a unit first reduces its block. Whatever block does
  not absorb reduces its HP. The unit **loses HP** only when that remainder is
  greater than 0. Enemies have no block.
- **FR-010** A card's **Perfect bonus** applies only when the beat that plays
  it is graded Perfect. For a charge, that is the release beat. All damage
  modifiers add up.
- **FR-011** Block gained adds to the player's current block. All block expires
  at step 4 of FR-006 on the fourth beat of every measure.
- **FR-012** **Groove** has a tier from ×1 to ×4 and a streak counter from 0 to
  3. Both start each room at ×1 and 0. Each beat is settled as follows:
  - A beat is **clean** when its input was graded Perfect or Good. This
    includes Rests, moves and reshuffle beats. Beats held during a charge are
    clean too (FR-014).
  - On a clean beat the streak counter increases by 1. When it reaches 4, the
    tier rises by one, capped at ×4, and the counter returns to 0.
  - On a Miss, the tier falls by one (never below ×1) and the counter returns
    to 0.
  - If the player lost HP at any point during the beat, the tier becomes ×1 and
    the counter 0. This overrides the two rules above. Damage that block
    absorbs completely is not HP loss.
- **FR-013** **Gold.** When a room is cleared, the player gains the room's base
  gold multiplied by the Groove tier at the moment the last enemy was removed.

### Charge

- **FR-014** A **Charge** card is played over three consecutive beats. Call
  them *c*, *c*+1 and *c*+2.
  - On beat *c*, the player presses an arrow key in direction *d* with the card
    selected. The press is judged as usual, and this beat's grade counts for
    Groove only. The player must keep that arrow held from then on.
  - Beat *c*+1 resolves on its own, at the time of the beat, as a clean beat
    with no action, as long as the arrow is still held.
  - On beat *c*+2, the player releases the arrow. The release is that beat's
    input and is judged against its window. If it is Perfect or Good, the card
    is played facing *d*.
  - If the arrow is released at any other moment, the release is judged under
    `beat-and-timing` FR-008. The charge is lost, the beat it falls on is a
    Miss, and the card goes to the discard pile unplayed.
  - Throughout the charge, other action inputs and selection keys are ignored.
    Enemies act on every beat as usual.

### Telegraphs

- **FR-015** Every enemy shows a telegraph of what it will do on the next beat.
  The telegraph is computed from the current board and updated after every beat
  resolves, and also during a count-in for beat 1. When the action shown would
  damage the player if nobody moved, the telegraph is marked with a warning.

### Interface

- **FR-016** The selected slot is highlighted. A card that cannot be played
  right now (for example during a reshuffle beat) is shown dimmed. The reach or
  area of the selected attack is drawn on the grid around the player.

## Non-Goals

- diagonal movement or attacks, and attacks with reach beyond 1 tile;
- enemy block, enemy buffs, and status effects;
- cards that cost anything other than the beat;
- discarding cards by hand, and hands larger than four.

## Success Metrics

- Each FR has a test that discriminates it (crypt-way §2). FR-006, FR-008,
  FR-012 and FR-014 each have a paired test: same board, one variable changed,
  opposite outcome.
- The acceptance playthrough of `basement-encounters` FR-004 passes.
- `cargo mutants` leaves no surviving mutants in the combat core.

## Open Questions

- When an attack is selected and the adjacent tile holds an enemy, the arrow
  always attacks. Should there be a way to step around an enemy without
  deselecting first?
- Should a lost charge keep Snare Roll in hand instead of discarding it?
