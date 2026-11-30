---
type: Product Requirements Document
title: Basement Enemies
description: 'The Bat, Skeleton, Green Slime and Echo Wisp, and the Bone Drummer boss: their HP, the notes each writes on the staff every turn, and how each reacts to the player''s composition.'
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

# Basement Enemies

## Status

Draft

## Problem

Enemies are what make composing a puzzle and performing a test. Each enemy
writes its notes on the staff before the player composes, so the player can
plan around them, and each reacts to the composition in one way, so the plan
is not just "fill the free slots". Each Basement enemy teaches one skill: the
Bat teaches placing a hit in its opening, the Skeleton parrying and the
downbeat Kick, and the Green Slime blocking what cannot be parried.

## Approach

Every enemy has an HP total and a **plan**: a looping list of turns, each
listing the notes it writes on the staff for that turn. The plan advances one
step per turn. A room gives each enemy its place in the row and its phase:
which step of the plan it uses on turn 1 (`basement-encounters`). Enemy notes
are judged and resolved as `combat` FR-012 describes.

## Requirements

- **FR-001** **Bat**, 4 HP. Its plan alternates two turns: **Swoop** on slot 3,
  then Swoop on slot 6. A Swoop deals 2 damage and can be parried.
  - The Bat is **airborne** throughout the measure, except on the two slots
    right after its Swoop. An Attack card that resolves against it while it is
    airborne **misses**: it deals no damage and has no other effect on it.
    Snare Roll still hits it (`drummer-starter-deck` FR-003).
  - A counter from a Perfect parry always hits it.
- **FR-002** **Skeleton**, 8 HP. Every turn it writes one **Strike** on a slot
  the room gives it. A Strike deals 5 damage and can be parried. A downbeat
  Kick Drum staggers it, which can push its Strike out of the measure
  (`drummer-starter-deck` FR-002).
- **FR-003** **Green Slime**, 6 HP. Its plan alternates two turns: a
  **wind-up** with no notes, then **SPLAT** on slot 7. SPLAT deals 4 damage and
  **cannot be parried**. It is not judged: it lands at its slot's time, the
  parry key does nothing on it, and it does not count for Groove. Block and
  evade still work against it.
- **FR-005** **Echo Wisp**, 7 HP. It **reacts** to the player's composition:
  every turn it writes one **Echo**, dealing 3 damage, which can be parried, on
  the first slot after the player's first note that holds no note. With no
  player note on the staff it sits on slot 1; if no slot after the first note
  is free, it writes nothing that turn. While composing, the Echo moves as the
  player places and removes cards, so it never blocks a placement (`combat`
  FR-007); once the performance starts, it stays where it is, except that a
  stagger moves it like any other note. It teaches that where the player starts
  playing decides where the hit comes.
- **FR-006** **The Bone Drummer**, the boss, 40 HP. Every turn it plays a
  **call** and expects an **answer**:
  - The call is a pattern of **Call** notes on slots 1 to 4. A Call deals 2
    damage and can be parried.
  - The **answer slots** are the call's slots moved four slots later, on 5 to
    8: a call on 1 and 3 is answered on 5 and 7.
  - At the end of the measure, the call is **answered** if every answer slot
    held a player note that was played (Perfect or Good), and no other slot
    from 5 to 8 held a player note that was played. A missed note, or a note
    skipped because its card failed, does not answer. The answer slots never
    move: a stagger moves the Call notes but not the answer.
  - An answered call deals 8 damage to the Bone Drummer. An unanswered one
    is its **drum solo**: it deals 6 damage to the player (9 in its second
    phase), applied as `combat` FR-015 says, before block and evade expire
    (`combat` FR-014).
  - Its plan has two **phases**. It is in its first phase while it has more
    than half its HP (more than 20), and in its second from the first turn it
    begins with 20 or less. The phase is decided at the start of each turn,
    and so are the call and the answer slots for that turn.

  | Phase | Calls, one per turn, looping                          | Drum solo |
  |-------|-------------------------------------------------------|-----------|
  | 1     | 1 3 · 1 2 · 2 4                                       | 6         |
  | 2     | 1 2 4 · 1 2 3 4 · 2 3 4 · 1 3 4                       | 9         |

  The plan's step advances one per turn, as for every enemy; each phase
  uses its own list at that step. It teaches listening to the measure and
  playing it back.
- **FR-004** The damage an enemy deals and the damage it takes follow `combat`
  FR-015. An enemy at 0 HP is removed at once, with its remaining notes
  (`combat` FR-013).

## Non-Goals

- elites that mix two plans;
- a boss that changes the song's tempo between phases. The song's beat
  clock (`audio-playback-is-the-beat-clock`) would have to change speed
  mid-room;
- enemies that rewrite their notes in response to the player's composition;
- random enemy behaviour. Every plan is fixed by the room, so a fight can be
  replayed exactly.

## Success Metrics

- Every enemy rule has a test, including: an attack that misses an airborne
  Bat and one that lands in its two open slots; a counter on an airborne Bat;
  a Skeleton Strike pushed out of the measure by a stagger; and a SPLAT that a
  parry cannot reduce but block can.
- In playtests, players place a hit in the Bat's opening by their second room.

## Open Questions

- Should the Skeleton's Strike move between turns, so its slot is not the same
  every measure?
- The Slime's SPLAT is not a note the player answers. Does it still read as
  part of the music?
