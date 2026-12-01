---
type: Product Requirements Document
title: Onboarding
description: A How to Play guide that explains the whole game before the first run, and telegraphs that say in words what every enemy note does and how to answer it.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-30T16:49:18Z
status: draft
lifecycle: draft
owner: []
decisions:
  - render-with-bevy-ui
  - content-as-rust-data
---

# Onboarding

## Status

Draft

## Problem

A newcomer who starts the demo meets a staff, a hand of cards and a row of
enemies with no explanation beyond a list of keys. The rules of composing,
performing, parrying, Groove and the run are only in the design documents.
The enemy notes say what they are called and how much they hurt, but not
what parrying them will do, whether they can be parried at all, or why
a slot is marked "opening" or "answer". Playtests can only answer whether
the game is fun if players understand what they are looking at.

## Approach

Two parts. A **How to Play** guide, a few pages of text with drawn examples
of staff cells, explains the whole game before the first run and can be
reopened from the title screen. In the room, the telegraphs explain
themselves: every enemy note on the staff names its owner, each enemy's
panel says how to answer each of its moves, and while composing an
**inspector** describes in full whatever is under the cursor. On screen a
slot is always named by its count, as the staff labels it.

## Requirements

### The How to Play guide

- **FR-001** The title screen offers **How to Play**, between Start and
  Calibrate (`demo` FR-001). It opens the guide on its first page, and
  leaving the guide returns to the title screen.
- **FR-002** The first time **Start** is chosen in a session, the guide opens
  first, and leaving it begins the run, unless the guide was already opened
  from the title screen. Later Starts, and Retry, begin the run at once.
- **FR-003** The guide shows one page at a time with its title, its number
  out of the total, and the keys. Right or Enter goes to the next page, and
  Enter on the last page leaves the guide. Left goes back a page, stopping at
  the first. Escape leaves the guide from any page. On a gamepad the D-pad,
  A or Start, and B do the same as the arrows, Enter and Escape (`demo`
  FR-012).
- **FR-004** The guide has these pages, in order. Every number in them comes
  from the rules, so the guide cannot disagree with the game:
  1. **The idea**: a turn is two measures of eight slots, one per beat,
     counted 1 to 8; the enemies write their notes first; the player composes
     around them, then performs the staff in time, and how well they play decides
     what the cards do.
  2. **Composing**: the hand of five cards keyed 1 to 5, patterns (`x` a
     note, `.` a rest), the cursor, placing and taking back, what blocks a
     placement, targets, hearing the staff and starting it, and the same
     on a gamepad (`demo` FR-012). Nothing is timed.
  3. **Performing**: the count-in and the playhead, hitting each of the
     player's notes with its card's colour key, the four colours and their
     keys and gamepad buttons (`combat` FR-024, `beat-and-timing` FR-005),
     the Perfect and Good windows (`beat-and-timing` FR-006), a card working
     only if all its notes are hit, a Miss failing only its card, a stray
     press or a wrong colour (`beat-and-timing` FR-006, FR-008), and
     calibration.
  4. **Enemy notes**: Space, or a shoulder button on a gamepad, parries an
     enemy note, and what a Perfect parry, a Good parry and a Miss each do
     (`combat` FR-012); notes that cannot be parried; block and evade
     (`combat` FR-015); and the inspector (FR-009).
  5. **Groove and the run**: Groove rising and falling (`combat` FR-018) and
     its damage bonus (FR-019), the finisher (FR-023), gold, the four rooms
     each 10 BPM faster than the last (`beat-and-timing` FR-001),
     HP carrying over (`demo` FR-004), and card rewards (`card-rewards`
     FR-003).
  6. **The Basement**: each enemy with its HP, its moves and their damage,
     and how to beat it (`basement-enemies`), the boss's call and answer
     included.
- **FR-005** Pages 1 and 4 show a row of example staff cells drawn exactly
  as the staff draws them (`combat` FR-021): page 1 a full staff with the
  count over each cell, page 4 a parryable enemy note, a note that cannot
  be parried and one of the player's notes.
- **FR-006** Every line of the guide fits the 1280×720 window without
  wrapping, and no page scrolls.

### Telegraphs

- **FR-007** On screen, a slot is named by its **count**, the number of its
  beat on the staff: slot 1 is "1", slot 2 "2", and so on to slot 8, "8".
  The staff labels each cell with its count, and every enemy panel,
  inspector line and notice uses counts.
- **FR-008** An enemy note's staff cell shows its owner's short name above
  the move and its damage (`combat` FR-021). An enemy's panel lists each of
  its moves this turn as the move, its damage, its counts and how to
  answer it: "parry" if it can be parried, and "block it" if not. No
  telegraph names the parry key; the staff cell shows it
  (`beat-and-timing` FR-015).
- **FR-009** While composing, the side panel's **inspector** describes the
  slot under the cursor, headed by its count:
  - an enemy note: its owner, its move and damage; for a parryable note,
    what a Perfect parry, a Good parry and a Miss would each do to the
    player and the enemy, counting any counter bonus (`card-rewards`
    FR-015); for one that cannot be parried, that it always lands and only
    block or evade help; and what is particular to its enemy (the Bat's
    opening after a Swoop, an Echo that follows the first note, a call to
    be answered);
  - one of the player's notes or rests: its card's name and text, and for a
    note, the colour of the key that plays it ("Hit it in time: blue key.");
  - a Bat's opening, or an answer slot: what it means and how to use it;
  - an empty slot: that a card placed there starts on it.

  No inspector line is wider than the side panel.

## Non-Goals

- an interactive tutorial that scripts the first room, pauses the music or
  forces moves. Room 1 already teaches each enemy one at a time
  (`basement-encounters`);
- remembering across sessions that the guide was seen (no saved settings,
  `demo`);
- tooltips or mouse hover; the game is played on the keyboard or a gamepad;
- explaining every reward card in the guide: each card's text is on the
  card, and the inspector repeats it.

## Success Metrics

- Every page of the guide, every inspector description and every enemy
  panel line is generated by tested code, with a test that it fits.
- In playtests, a newcomer who read the guide can say what parrying does to
  an enemy note and why SPLAT cannot be parried, without asking.
- Fewer than one in five playtesters asks what a staff cell means during
  their first room.

## Open Questions

- Should the guide open again after a defeat in room 1?
