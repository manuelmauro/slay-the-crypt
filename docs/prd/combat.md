---
type: Product Requirements Document
title: Combat Rules
description: 'Turn-based card combat in two phases: compose two measures by placing cards on a one-lane staff around the enemies'' notes, then perform them in time. Failed cards, the finisher, parries, block and evade, Groove, victory and defeat.'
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

A fight has to ask for two different skills without asking for both at once:
deciding what to play, and playing it in time. An earlier draft made every
beat a decision under time pressure. At 90 BPM that left about 667 ms to read
the enemies, choose a card and hit the beat, which was too much to take in.
A later draft gave each slot an eighth note, and a playtester found hitting
both a beat and its "and" too hardcore at 70 to 90 BPM, so each slot is now a
quarter note: half the hit rate at the same song tempo. The same playtester
asked for different buttons for different cards, so each card has a
**colour**, and each colour its own key.

Splitting each turn into an untimed **composing** phase and a timed
**performance** keeps the deckbuilder's thinking and the rhythm game's
execution, one after the other. Composing is where the deck matters: cards
compete for room on the staff and have to fit around what the enemies will
do. Performing is where timing matters: how well each note is played scales
what the cards do.

Every rule below is specific enough that two implementations would agree note
for note, and the acceptance playthrough (`basement-encounters` FR-004) is the
test of that.

## Approach

The player faces a row of enemies. Each turn is two measures, shown as a
**staff** of eight slots, one per beat, on a single lane. The enemies' notes
for the coming turn are already written on it. The player composes by placing
cards from their hand on the free slots, then performs the staff: the music
counts in,
and the player plays each of their own notes with the key of its card's
colour and parries the enemies' notes with another key. Cards resolve as they are played. A missed note fails
only its own card, and a staff played cleanly up to its last card earns that
card a **finisher**. The music keeps looping the whole time, so the pulse never
stops.

## Requirements

### Enemies and the player

- **FR-001** The enemies stand in a **row** of up to three places, in the
  order the room lists them, from left to right. When an enemy is removed, the
  others keep their order and the row closes up.
- **FR-002** The player has 30 maximum HP, and starts each room with the HP
  given in `demo` FR-004. Every HP value is a whole number and never goes
  below 0.

### Turns and the staff

- **FR-003** A fight is a sequence of **turns**. Each turn has a **composing
  phase**, then a one-measure count-in, then a **performance** of the staff's
  two measures (`beat-and-timing` FR-002, FR-003).
- **FR-004** The **staff** is two measures divided into eight **slots** of a
  quarter note (one beat) each, numbered 1 to 8. Slots 1, 3, 5 and 7 are the
  **odd beats** and slots 2, 4, 6 and 8 the **even beats**; slot 1 is the
  **downbeat**. Each slot holds at most one **note**: one of the
  player's, or one of an enemy's.

### Deck and hand

- **FR-005** At the start of a room, the run's deck (`card-rewards` FR-001)
  is shuffled into the draw pile
  and the discard pile is empty. The hand has five **places**, keyed **1** to
  **5**, each holding at most one card. At the start of each turn the player
  draws a card into each empty place, in order, until all five are filled or
  the draw pile and discard pile are both empty. When the draw pile is empty
  and a card must be drawn, the discard pile is shuffled to form a new draw
  pile.
- **FR-006** At the end of each turn, every card in hand that was not placed,
  and every placed card, goes to the discard pile.

### Composing

- **FR-007** At the start of the composing phase, each living enemy writes its
  notes for the coming turn on the staff (`basement-enemies`). The player
  then places cards from their hand on the staff. A card covers as many
  consecutive slots as its **length**, starting at the slot the player chooses,
  and has a **pattern** that says which of those slots hold its notes; the
  others are rests (`drummer-starter-deck` FR-001). A placement is valid only
  when:
  - every slot it covers is on the staff (slot 8 or before);
  - none of its slots is covered by another placed card;
  - none of its note slots holds an enemy note, except a **reactive** one,
    which moves out of the way (`basement-enemies` FR-005);
  - its card's own placement rule, if any, is met.

  The game refuses an invalid placement and the card stays in hand. Reactive
  enemy notes are written again after every placement and removal.
- **FR-008** Each placed Attack card has a **target**, chosen while composing
  from the living enemies. It defaults to the leftmost enemy. If the target has
  died by the time the card resolves, the card hits the leftmost living enemy
  instead.
- **FR-009** A card keeps its place in the hand, and so its key, for the whole
  turn. Placing a card leaves its place empty, and that key then does nothing.
  While composing, the player can remove a placed card, which returns it to its
  own place, and move between cards and slots freely. Nothing
  is timed. The player ends the composing phase when ready, with any number of
  cards placed, including none.

### Performing

- **FR-010** During the performance, the player's notes are played with the
  **colour keys**, each note with the key of its card's colour (FR-024), and
  the **parry** key answers the enemies' notes. A colour key pressed on a
  note of another colour is a Miss on it (`beat-and-timing` FR-005, FR-006). Each note is judged on its
  own (`beat-and-timing` FR-006 to FR-009), except enemy notes that cannot be
  parried, which simply happen at their slot's time.
- **FR-011** **Resolving and failing.** A card resolves at the moment its last
  note is judged, if every one of its notes was Perfect or Good. Its grade is
  **Perfect** if every note was Perfect, and otherwise **Good**. If any of its
  notes is a Miss, that card **fails**: it has no effect, and its remaining
  notes are no longer judged. The player's other cards are not affected.
- **FR-012** **Enemy notes.** When an enemy note is judged, its action happens
  (`basement-enemies`). An attack note can be parried, unless the enemy's rules
  say otherwise:
  - a **Perfect** parry prevents all of its damage, and the enemy takes 2
    damage (a **counter**);
  - a **Good** parry halves its damage, rounded down;
  - a counter bonus (`card-rewards` FR-015) adds to what a parry deals back;
  - a Miss lets all of its damage through.

  Parrying is independent of the player's cards: enemy notes are judged
  whether or not any card has failed.
- **FR-013** Within the performance, things happen in time order, slot by slot. An
  enemy that reaches 0 HP is removed at once, and its remaining notes are
  removed from the staff. The room is **cleared** as soon as no enemy remains,
  and the turn stops at that point. If the player reaches 0 HP, the run ends at
  once (`demo` FR-007).
- **FR-014** At the end of the performance, a boss's call is settled first
  (`basement-enemies` FR-006); if that ends the room or the run, nothing
  else happens. Then all block and evade expire, an unused
  fill bonus and any counter bonus expire, the Groove for the turn is settled (FR-018), and the
  next turn begins.

### Damage, block and evade

- **FR-015** **Damage to the player** is applied in this order: first any
  parry reduction (FR-012); then, if the player has **evade** and damage is
  left, the evade is used up and prevents all of it; otherwise block absorbs
  what it can and the rest reduces HP. The player **loses HP** only when that
  remainder is greater than 0. **Damage to an enemy** reduces its HP. Enemies
  have no block.
- **FR-016** A card's **Perfect bonus** applies only when the card resolves
  with the grade Perfect (FR-011). All damage modifiers add up.
- **FR-017** Block gained adds to the player's current block. The player has
  evade or not; gaining it again does not stack.

### Groove and gold

- **FR-018** **Groove** has a tier from ×1 to ×4. It starts each room at ×1. At
  the end of each performance:
  - if the player lost HP during the performance, the tier becomes ×1;
  - otherwise, if every judged note of the performance was Perfect or Good, the
    tier rises by one, capped at ×4. The skipped notes of a failed card and
    unparryable enemy notes
    are not judged and do not count;
  - otherwise the tier falls by one, never below ×1.

  Lock In changes this settling for its turn (`card-rewards` FR-011).
- **FR-019** Every Attack card deals 1 extra damage for each Groove tier above
  ×1, to each enemy it hits.
- **FR-020** **Gold.** When a room is cleared, the player gains the room's base
  gold multiplied by the Groove tier at that moment.

### Telegraphs and interface

- **FR-021** The enemies' notes for the coming turn are their telegraph:
  each shows which enemy it belongs to, what it does, and its damage. A note
  that cannot be parried looks different. Each enemy also shows its state when
  one applies (airborne, staggered) and its HP. `onboarding` FR-007 to
  FR-009 say how the telegraph is worded.
- **FR-022** While composing, the staff shows every note and rest, which
  placements are valid for the selected card, and each placed attack's target.
  During the performance a playhead moves along the staff, failed cards are
  shown dimmed, and each note shows its grade once judged. A finisher is
  announced when it fires.

### Finisher

- **FR-023** When the player's last card on the staff resolves, and every
  note judged in the performance so far was Perfect or Good, that card is a
  **finisher**: an Attack deals 3 extra damage to each enemy it hits, and a
  card that gains block gains 3 extra block. Any other Skill gains nothing
  extra. Enemy notes judged after the finisher do not take it
  back.

### Card colours

- **FR-024** Every card has a **colour**, which says which key plays its
  notes (`beat-and-timing` FR-005). A starter card, which has no style
  (`card-rewards` FR-002), is **red** if it is an Attack and **blue** if it is
  a Skill. A reward card, which has a style, is **yellow** if it is an Attack
  and **green** if it is a Skill. So the starter deck uses two colours and
  rewards add up to two more. A placed card's cells on the staff are tinted
  with its colour, each card in hand has a border in its colour, and the
  controls legend lists the four colours with their keys, dimming any
  colour the deck has no card of.

## Non-Goals

- more than one lane. Lanes for kick, snare and cymbal are a possible later
  constraint and source of difficulty, once one lane is proven;
- a chain, where a Miss also fails every later card, and an all-or-nothing
  performance. Failing only the missed card means a single mistake costs exactly
  what was fumbled; the finisher and Groove reward playing the whole staff
  cleanly instead;
- a board, positions or movement. They made the game play like a grid-based
  rhythm crawler;
- enemy block, enemy buffs, and status effects other than stagger and
  airborne;
- cards that cost anything other than room on the staff;
- a staff longer than eight slots, notes shorter than a quarter note, and
  sustained notes.

## Success Metrics

- Each FR has a test that discriminates it (crypt-way §2). FR-007, FR-011,
  FR-012, FR-015, FR-018 and FR-023 each have a paired test: same turn, one variable
  changed, opposite outcome.
- The acceptance playthrough of `basement-encounters` FR-004 passes.
- `cargo mutants` leaves no surviving mutants in the combat core.
- In playtests, players spend under 20 seconds composing a typical turn once
  they know the cards.
- In playtests, players say they lost a card to a missed note, not to
  confusion about what they had placed.

## Open Questions

- Five cards for eight slots: is the staff too roomy or too tight?
- Is +3 the right size for the finisher, and should it grow with Groove?
