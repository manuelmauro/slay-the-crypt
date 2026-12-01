---
type: Product Requirements Document
title: Card Rewards
description: 'After each cleared room the player takes one of three cards, one from each of three styles (Groove, Syncopation, Control), into a deck that lasts the whole run.'
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-30T10:36:54Z
status: draft
lifecycle: draft
owner: []
decisions:
  - content-as-rust-data
  - pure-beat-stepped-combat-core
---

# Card Rewards

## Status

Draft

## Problem

With a fixed deck there is no deckbuilding: every run plays the same twelve
cards, and nothing the player does in one room changes the next. A
deckbuilder needs the smallest version of its core loop: win a fight, choose a
card, and carry the deck you built into the next fight. The choice is only
interesting if the cards on offer pull in different directions, so that
picking one says something about how the player wants to play.

## Approach

The run keeps one deck. It starts as the starter deck (`drummer-starter-deck`
FR-001), and every room shuffles it afresh. After each cleared room that is
not the last, the player is offered three cards and takes one, or none.

The cards on offer come from a **reward pool** built around three **styles**,
each a different answer to "what makes a turn good?":

- **Groove** rewards playing whole turns cleanly: cards that grow with the
  Groove tier, or that protect it.
- **Syncopation** lives on the even beats and in the silences: even-beat and
  rest-shaped cards that hit hard and are hard to play.
- **Control** works on the enemies' notes: cancelling them, moving them, and
  paying off parries.

Each offer holds one card of each style, so every reward is a choice between
three ways to play. The four positional cards of `drummer-starter-deck`
(FR-006 to FR-009) join the pool; the other ten cards are new.

## Requirements

- **FR-001** **The run's deck.** A run starts with the starter deck. Cards
  taken as rewards are added to it, and it lasts until the run ends. At the
  start of each room the whole deck is shuffled into the draw pile
  (`combat` FR-005).
- **FR-002** **The reward pool**, by style:

  | Style       | Cards                                                     |
  |-------------|-----------------------------------------------------------|
  | Groove      | Ghost Note, Backbeat, Steady Hands, Crescendo, Lock In    |
  | Syncopation | Rimshot, Breath, Upstroke, Push, Clave                    |
  | Control     | Cymbal Choke, Sidestick, Cowbell, Cross Stick             |

  Ghost Note, Rimshot, Breath and Cymbal Choke are specified in
  `drummer-starter-deck` FR-006 to FR-009; the others in FR-008 to FR-017
  below. The starter deck's cards are in no style and are never offered.
- **FR-003** **The offer.** When a room that is not the run's last has been
  cleared and its performance has played out (`demo` FR-005), the player is
  offered three cards: one from each style's pool, each chosen at random with
  equal chance, shown in the order Groove, Syncopation, Control. The choice
  comes from the run's seed, so the same seed offers the same cards. Tests may
  fix the offer instead.
- **FR-004** **Taking a card.** Keys 1, 2 and 3 take the first, second and
  third card, which joins the deck. One card is **selected**, at first the
  first: Left and Right move the selection, stopping at either end, and
  Enter takes the selected card. Backspace skips the reward and the deck is
  unchanged. On a gamepad, the D-pad's left and right move the selection, A
  takes it and B skips (`demo` FR-012). Either way the choice is final, and
  the next room begins in its first composing phase, at its faster tempo
  (`beat-and-timing` FR-001). Until then no other key does anything, and the
  music keeps playing.
- **FR-005** **The reward screen** shows each offered card's key, name, icon,
  pattern, card text and style, framed by a border in its colour (`combat`
  FR-024), with a white outline around the selected card; the number of
  cards in the deck; and how to choose and skip. A card whose colour the deck
  has no card of adds to its style "NEW KEY" and its colour key, as in
  "GROOVE  -  NEW KEY K" (or the gamepad button, `demo` FR-012).
- **FR-006** During a room, the side panel shows the number of cards in the
  run's deck.
- **FR-007** The victory and defeat screens list the deck at the end of the
  run: each card with its number of copies, the starter cards first and then
  each style's cards under the style's name, so the player can see and name
  the deck they built.

### The new cards

In the patterns, `x` is a note and `.` a rest, one character per slot. Every
card below is an Attack aimed at a target (`combat` FR-008), except where it
says Skill. As for every Attack, Groove (`combat` FR-019), the fill bonus
(`drummer-starter-deck` FR-004), a ghost bonus (FR-007 there) and the
finisher (`combat` FR-023) add to its damage, and it misses an airborne Bat
(`basement-enemies` FR-001).

| Card         | Style       | Type   | Length | Pattern    | Placement rule        | Effect                                                                   | Perfect bonus |
|--------------|-------------|--------|--------|------------|-----------------------|--------------------------------------------------------------------------|---------------|
| Backbeat     | Groove      | Attack | 1      | `x`        | on beat 3 or 7        | Deal 3 damage, +2 for each Groove tier above ×1.                          | +2 damage     |
| Steady Hands | Groove      | Skill  | 2      | `x.`       | none                  | Gain 3 block, +2 for each Groove tier above ×1.                           | +2 block      |
| Crescendo    | Groove      | Attack | 3      | `xxx`      | none                  | Deal 5 damage, or 10 if the turn is clean so far.                         | +2 damage     |
| Lock In      | Groove      | Skill  | 1      | `x`        | none                  | Groove cannot fall at the end of this turn.                              | It rises by one instead |
| Upstroke     | Syncopation | Attack | 4      | `.x.x`     | starts on an odd beat | Deal 9 damage.                                                            | +4 damage     |
| Push         | Syncopation | Attack | 1      | `x`        | on an even beat       | Deal 10 damage. If it fails, lose 3 HP.                                   | +3 damage     |
| Clave        | Syncopation | Attack | 8      | `x..x..x.` | none                  | Deal 15 damage.                                                           | +5 damage     |
| Sidestick    | Control     | Skill  | 1      | `x`        | none                  | Your parries this turn deal 3 more damage back.                          | 5 instead of 3 |
| Cowbell      | Control     | Attack | 2      | `x.`       | none                  | Deal 2 damage and stagger the target.                                     | +2 damage     |
| Cross Stick  | Control     | Skill  | 2      | `xx`       | none                  | Gain 2 block for each enemy note still to come this turn.                | 3 per note    |

- **FR-008** **Backbeat.** "On beat 3 or 7" means slot 3 or 7. Its +2 per
  Groove tier is on top of `combat` FR-019's +1.
- **FR-009** **Steady Hands.** The Groove tier is the one when it resolves.
- **FR-010** **Crescendo.** "Clean so far" means that, when it resolves, no
  note judged in the turn has been a Miss (`combat` FR-018), enemy notes
  included. Its own notes are clean, or it would have failed. The Perfect
  bonus adds to the 5 or the 10.
- **FR-011** **Lock In.** At the end of the turn in which it resolved,
  Groove is settled as usual (`combat` FR-018), except that it ends no lower
  than it started, even if the player lost HP. If Lock In resolved Perfect,
  Groove instead rises by one, capped at ×4, whatever happened. Lock In gains
  no block, so a ghost bonus or the finisher adds nothing to it.
- **FR-012** **Upstroke.** "Starts on an odd beat" means slot 1, 3 or 5, so
  its two notes fall on even beats.
- **FR-013** **Push.** "On an even beat" means slot 2, 4, 6 or 8. If Push
  fails (`combat` FR-011), the player loses 3 HP at once. Block and evade do
  not prevent it, it counts as losing HP for Groove (`combat` FR-018), and it
  can defeat the player.
- **FR-014** **Clave.** It covers the whole staff, so it can only start on
  slot 1. Its rests may lie over enemy notes (`combat` FR-007).
- **FR-015** **Sidestick.** When it resolves, it grants a **counter bonus**
  of 3, or 5 if Perfect. For the rest of the turn, every parried enemy
  note also deals the counter bonus to its enemy: a Perfect parry deals its
  counter (`combat` FR-012) plus the bonus, and a Good parry, which still
  halves the damage, deals the bonus. A second Sidestick replaces the bonus
  instead of adding to it. It expires at the end of the turn.
- **FR-016** **Cowbell.** The stagger is that of `drummer-starter-deck`
  FR-002: it happens only if the target survives the damage, and it moves the
  target's notes after Cowbell's note. Unlike Kick Drum, it staggers from any
  slot.
- **FR-017** **Cross Stick.** "Still to come" means the enemy notes on later
  slots than its last note that have not been judged, removed or landed when
  it resolves. A ghost bonus and the finisher add to its total block.

## Non-Goals

- card rarity, and offers weighted by rarity or by the deck;
- removing, upgrading or transforming cards, and buying cards with gold;
- a reroll of the offer;
- rewards after the run's last room, where there is nothing left to use them
  on;
- other characters' pools.

## Success Metrics

- Every new card's effect and Perfect bonus has a test, and each placement
  rule has a paired test: same turn, card moved by one slot, opposite
  outcome.
- The offer, the take and the skip, and the deck carried into the next room,
  are tested through a headless app.
- Asked at the end of a run, most playtesters can describe the deck they
  built in terms of the three styles.
- Over a playtest session, every style is taken at least once by some player.

## Open Questions

- Is one card per style the right offer, or does a free choice of three from
  the whole pool make better decks?
- Clave takes the whole staff: is 15 damage enough to pay for a turn with
  one card?
