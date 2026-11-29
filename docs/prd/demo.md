---
type: Product Requirements Document
title: Rhythm Deckbuilder Demo
description: 'A playable vertical slice: the Drummer''s starter deck fighting through two rooms of The Basement at a chosen tempo, in real-time rounds of preview and execution, with calibration, Groove, victory and defeat.'
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: draft
owner: []
decisions:
  - use-bevy
  - audio-playback-is-the-beat-clock
  - judge-input-at-frame-time
  - pure-beat-stepped-combat-core
  - content-as-rust-data
  - procedural-placeholder-assets
  - render-with-bevy-ui
---

# Rhythm Deckbuilder Demo

## Status

Draft

## Problem

slay-the-crypt rests on one untested idea: a deckbuilder where **each round
is four bars of music**. The player reads the enemies' attacks while two bars
preview them, then answers them live over the next two, firing the cards in
hand with their keys on the beat and parrying with Space. How well they play
decides what the cards do. Whether that is fun depends on things only a
playable build can show: whether the preview gives enough time to plan,
whether the execution feels fair and worth getting right, and whether choosing
cards in real time still feels like a deckbuilder. Building the run structure, the map or
more characters before answering that would be building on a guess.

## Approach

A vertical slice with one character, one zone and one song. The Drummer takes
the starter deck (`drummer-starter-deck`) through the two hand-authored rooms
of The Basement (`basement-encounters`). The rooms are populated by the zone's
three enemies (`basement-enemies`) and played under the beat rules
(`beat-and-timing`) and the combat rules (`combat`). The demo has a title
screen, a calibration screen and a victory or defeat screen, and nothing else.

## Requirements

- **FR-001** Launching the game opens a title screen with **Start**,
  **Calibrate**, **Tempo** and **Quit**. Tempo shows the chosen tempo and
  steps through 70, 80 and 90 BPM with Left and Right, or Enter
  (`beat-and-timing` FR-001).
- **FR-002** **Calibrate** opens the calibration screen (`beat-and-timing`
  FR-010, FR-011) and returns to the title screen when it is done.
- **FR-003** **Start** begins a run. A run is room 1 and then room 2 of
  `basement-encounters`, in that order.
- **FR-004** At the start of each room, the player's deck is rebuilt from the
  full starter deck and shuffled (`combat` FR-005), block is 0, Groove is ×1,
  and the first round begins on the song's next bar (`beat-and-timing`
  FR-003).
  HP is 30 at the start of room 1 and carries over unchanged into room 2.
- **FR-005** When a room is cleared or the player is defeated, the rest of
  that round's execution still plays: the playhead runs to the end of the
  timeline, and a banner over it says **ROOM CLEARED** with the gold gained,
  or **DEFEATED**. Keys other than Escape do nothing until the execution ends.
  Then, after room 1, room 2 begins with its first round; after room 2, the victory
  screen opens (FR-006); after a defeat, the defeat screen opens (FR-007). The
  music keeps playing throughout.
- **FR-006** When room 2 has been cleared (FR-005), the victory screen shows: rounds taken in
  each room, HP remaining, total gold, and the number of Perfect, Good and Miss
  grades over the whole run. From there the player returns to the title screen.
- **FR-007** When the player's HP reaches 0, the run ends: after the execution
  (FR-005), the defeat screen shows the same statistics as FR-006, counted up to that slot.
  It offers **Retry**, which starts a new run from room 1, and **Title**.
- **FR-008** Pressing Escape during a room pauses it. The music and the clock
  stop, and nothing is judged while paused. Resuming restarts the current
  round from its preview at the song's next bar; slots already judged stay
  judged (`beat-and-timing` FR-003).
- **FR-009** During a room, all of the following are visible at once without
  scrolling, in a 1280×720 window: the row of enemies with their HP and state,
  the timeline with every revealed slot, the four cards in hand with their
  keys, the current target, the player's HP, block and evade, the Groove tier,
  gold, whether the round is in preview or execution with its bar and beat,
  and the grade of each judged slot.
- **FR-010** Every card and enemy action is identified by an icon. Card text is
  at most one short line.

## Non-Goals

These ideas are part of the game's direction but are out of the demo:

- the map, and fights, elites, shops, events and rest sites as map nodes;
- card rewards, card removal, relics and gold spending (gold is earned and
  shown only);
- characters other than the Drummer, and zones other than The Basement;
- bosses, elites and tempo changes between fight phases;
- the song-length timer and its Encore phase (the song loops for as long as a
  room lasts);
- syncopation cards, combo effects beyond the finisher, and Rest cards;
- adaptive music layers driven by Groove;
- meta-progression and unlocks;
- the untimed accessibility mode with no timing requirement;
- gamepad input, remapping, saved settings (calibration lasts for the session),
  localisation;
- shipping builds for anything other than the development machine (macOS).

## Success Metrics

- The acceptance playthrough of room 1 (`basement-encounters` FR-004)
  passes as an automated test, note for note.
- At least five playtesters each clear room 1 within three attempts after
  calibrating.
- No more than one of those five reports that the timing felt unfair after
  calibration.
- Asked after the run, a majority of playtesters can name the pattern of at
  least two of the three enemies without looking.

## Open Questions

- Is two rooms enough to judge the core loop, or does the demo need a third
  room that combines all three enemies?
- Should a defeat in room 2 offer a retry of room 2 alone?
