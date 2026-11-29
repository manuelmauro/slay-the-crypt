---
type: Product Requirements Document
title: Combat Rules
description: 'Real-time card combat in rounds of four bars: two preview bars reveal the enemies'' attacks and the open slots, then two execution bars where the player fires the four cards in hand with their keys and parries with Space. Groove, the finisher, block and evade, victory and defeat.'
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

The previous draft split each turn into an untimed composing phase and a timed
performance. Composing read as a puzzle, but it stopped the music's momentum
every measure, and it made the hand a set of pieces to fit rather than moves to
make. The game should feel like playing an instrument: the player reads what is
coming while the music plays, then answers it in time, with no pause in
between.

Every rule below is specific enough that two implementations would agree beat
for beat, and the acceptance playthrough (`basement-encounters` FR-004) is the
test of that.

## Approach

The player faces a row of enemies. A fight is a sequence of **rounds**, each
four bars of 4/4, and the rounds follow each other with no gap. At the start
of a round the player is dealt four cards, each bound to one of the keys **D**,
**F**, **J** and **K**, and the enemies write their attacks on a **timeline**
of eight one-beat **slots**. During the two **preview** bars a playhead sweeps
the timeline and reveals the enemies' attacks and the open slots between them;
nothing can be played. During the two **execution** bars the playhead sweeps
the timeline again, live: on each open slot the player can fire any card in
hand by pressing its key on the beat, and on each enemy attack they can parry
with **Space**. Cards are not used up: the same card can be fired on every open
slot. A card fired off the beat does not fire.

## Requirements

### Enemies and the player

- **FR-001** The enemies stand in a **row** of up to three places, in the
  order the room lists them, from left to right. When an enemy is removed, the
  others keep their order and the row closes up.
- **FR-002** The player has 30 maximum HP, and starts each room with the HP
  given in `demo` FR-004. Every HP value is a whole number and never goes
  below 0.

### Rounds and the timeline

- **FR-003** A fight is a sequence of **rounds**. Each round is four bars:
  bars 1 and 2 are the **preview**, bars 3 and 4 the **execution**
  (`beat-and-timing` FR-002, FR-003). The next round's preview starts on the
  beat after the execution ends.
- **FR-004** The **timeline** is the two execution bars divided into eight
  **slots** of one beat each, numbered 1 to 8. Slots 1 and 5, the first beat
  of each execution bar, are the **downbeats**. Each slot is either an
  **enemy note**, holding one enemy's attack, or **open**.

### Deck and hand

- **FR-005** At the start of a room, the deck is shuffled into the draw pile
  and the discard pile is empty. The hand has four **places**, bound to the
  keys **D**, **F**, **J** and **K** from left to right. At the start of each
  round the player draws a card into each place, in order, until all four are
  filled or the draw pile and discard pile are both empty. When the draw pile
  is empty and a card must be drawn, the discard pile is shuffled to form a new
  draw pile.
- **FR-006** At the end of each round, every card in hand goes to the discard
  pile, whether it was fired or not.
- **FR-007** A card is not used up by firing it. During one round it can be
  fired any number of times, once per open slot.

### Preview

- **FR-008** At the start of the preview, the hand is dealt (FR-005) and each
  living enemy writes its notes for the round on the timeline
  (`basement-enemies`). During the preview a playhead sweeps the timeline, one
  slot per beat. As it reaches each slot, that slot is **revealed**: an enemy
  note shows its enemy, its move and its damage, and an open slot shows that a
  card can land there. A revealed slot stays visible for the rest of the
  round. Card keys and Space do nothing during the preview.

### Execution

- **FR-009** During the execution, the playhead sweeps the timeline again, in
  time with the music, and every slot is played at its beat:
  - on an **open** slot, pressing a card key inside the slot's window
    (`beat-and-timing` FR-006) **fires** that key's card with the press's
    grade, Perfect or Good. At most one card fires per open slot. A press that
    misses the window spends the slot as a **Miss**, and no card fires
    (`beat-and-timing` FR-008). An open slot with no press is a **rest**: it
    has no effect and is not judged;
  - on an **enemy note**, the enemy's move happens, answered by Space
    (FR-011).
- **FR-010** **Targets.** An Attack hits the leftmost living enemy that is
  not airborne (`basement-enemies` FR-001), or the leftmost living enemy if
  all are airborne. The player can instead **focus** an enemy with Tab, which
  cycles from automatic targeting through each living enemy from left to right
  and back to automatic, at any time during the round. While an enemy is
  focused, every Attack hits it. If the focused enemy dies, targeting returns
  to automatic.
- **FR-011** **Enemy notes.** When an enemy note is judged, its action happens
  (`basement-enemies`). An attack note can be parried with Space, unless the
  enemy's rules say otherwise:
  - a **Perfect** parry prevents all of its damage, and the enemy takes 2
    damage (a **counter**);
  - a **Good** parry halves its damage, rounded down;
  - a Miss, or no press, lets all of its damage through.

  Parrying is optional. A player who only fires cards takes every hit.
- **FR-012** Within the round, things happen in time order, slot by slot. An
  enemy that reaches 0 HP is removed at once, and its remaining notes are
  removed from the timeline, which makes their slots open. The room is
  **cleared** as soon as no enemy remains. If the player reaches 0 HP, the run
  ends at once (`demo` FR-007).
- **FR-013** At the end of the execution, all block and evade expire, an
  unused fill bonus expires, the Groove for the round is settled (FR-018), the
  hand is discarded (FR-006), and the next round begins.

### Damage, block and evade

- **FR-014** A fired card's effect depends on its grade: its **Perfect bonus**
  applies only when it fired Perfect (`drummer-starter-deck` FR-001). All
  damage modifiers add up.
- **FR-015** **Damage to the player** is applied in this order: first any
  parry reduction (FR-011); then, if the player has **evade** and damage is
  left, the evade is used up and prevents all of it; otherwise block absorbs
  what it can and the rest reduces HP. The player **loses HP** only when that
  remainder is greater than 0. **Damage to an enemy** reduces its HP. Enemies
  have no block.
- **FR-016** Block gained adds to the player's current block. The player has
  evade or not; gaining it again does not stack.

### Finisher

- **FR-017** A card fired on slot 8, when every note judged so far in the
  round was Perfect or Good, is a **finisher**: an Attack deals 3 extra damage
  to each enemy it hits, Guard Roll gains 3 extra block, and Drum Fill gains
  nothing extra. When an enemy note is on slot 8, there is no finisher that
  round, unless a stagger or a death clears the slot first.

### Groove and gold

- **FR-018** **Groove** has a tier from ×1 to ×4. It starts each room at ×1. At
  the end of each round:
  - if the player lost HP during the round, the tier becomes ×1;
  - otherwise, if at least one card fired and every judged note of the round
    was Perfect or Good, the tier rises by one, capped at ×4. Rests and
    unparryable enemy notes are not judged and do not count;
  - otherwise the tier falls by one, never below ×1.
- **FR-019** Every Attack deals 1 extra damage for each Groove tier above ×1,
  to each enemy it hits.
- **FR-020** **Gold.** When a room is cleared, the player gains the room's base
  gold multiplied by the Groove tier at that moment.

### Telegraphs and interface

- **FR-021** Each revealed enemy note is its telegraph: it shows which enemy it
  belongs to, what it does, its damage, and **SPACE** if it can be parried. A
  note that cannot be parried looks different. Each enemy also shows its HP,
  its state when one applies (airborne, staggered), and whether it is the
  current target.
- **FR-022** The four cards in hand are shown in a row, each with its key
  (**D**, **F**, **J**, **K**) drawn large on the card in the key's own colour.
  When a card fires, its card flashes and the slot it fired on shows that
  card's icon and key in the same colour. Each slot shows its grade once
  judged. The screen shows whether the round is in its preview or its
  execution, and which bar and beat it is on. A finisher is announced when it
  fires.

## Non-Goals

- cards of different lengths, patterns of several notes, and placement rules.
  All cards are one slot long for now;
- choosing which slots the player's cards will land on ahead of time. The
  preview shows only the enemies' notes and the open slots;
- a separate lane for parries. Enemy notes and open slots share one lane, so
  a slot is either answered with Space or used for a card;
- a board, positions or movement;
- enemy block, enemy buffs, and status effects other than stagger and
  airborne;
- cards that cost anything to fire;
- rounds other than two preview and two execution bars, and slots shorter
  than a beat.

## Success Metrics

- Each FR has a test that discriminates it (crypt-way §2). FR-009, FR-010,
  FR-011, FR-015, FR-017 and FR-018 each have a paired test: same round, one
  variable changed, opposite outcome.
- The acceptance playthrough of `basement-encounters` FR-004 passes.
- `cargo mutants` leaves no surviving mutants in the combat core.
- In playtests, players fire a card on most open slots by their second room.
- In playtests, players say they lost a card to their timing, not to
  confusion about which key fires which card.

## Open Questions

- Four keys plus Space and Tab: is that too many to hold at 80 BPM, and should
  automatic targeting be the only targeting?
- Cards are not used up, so the best card in hand can be fired every slot.
  Does the hand still offer a choice, or should firing a card cost something?
- Is slot 8 the right place for the finisher, given that some enemies attack
  there?
