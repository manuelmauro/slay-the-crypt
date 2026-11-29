---
type: Product Requirements Document
title: Rhythm Deckbuilder Demo
description: 'A playable vertical slice: the Drummer''s starter deck fighting through two rooms of The Basement at 90 BPM, with calibration, count-in, Groove, victory and defeat.'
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

slay-the-crypt rests on one untested idea: in a deckbuilder, **the beat is the
energy**. The music runs constantly, the player can play one card per beat, and
every turn becomes "decide before the next downbeat". Whether that is fun
depends on things only a playable build can show: whether a grid, a hand and
enemy telegraphs can be read at 90 BPM, whether the timing feels fair, and
whether Groove creates a real dilemma. Building the run structure, the map or
more characters before answering that would be building on a guess.

## Approach

A vertical slice with one character, one zone and one song. The Drummer takes
the starter deck (`drummer-starter-deck`) through the two hand-authored rooms
of The Basement (`basement-encounters`). The rooms are populated by the zone's
three enemies (`basement-enemies`) and played under the beat rules
(`beat-and-timing`) and the combat rules (`combat`). The demo has a title
screen, a calibration screen and a victory or defeat screen, and nothing else.

## Requirements

- **FR-001** Launching the game opens a title screen with three choices:
  **Start**, **Calibrate** and **Quit**.
- **FR-002** **Calibrate** opens the calibration screen (`beat-and-timing`
  FR-010, FR-011) and returns to the title screen when it is done.
- **FR-003** **Start** begins a run. A run is room 1 and then room 2 of
  `basement-encounters`, in that order.
- **FR-004** At the start of each room, the player's deck is rebuilt from the
  full starter deck and shuffled, the hand is drawn (`combat` FR-004), block is
  0, Groove is ×1, and the room's count-in plays (`beat-and-timing` FR-003).
  HP is 30 at the start of room 1 and carries over unchanged into room 2.
- **FR-005** When room 1 is cleared, room 2 starts as soon as the beat on
  which it was cleared has resolved. The music keeps playing, and room 2 opens
  with its own count-in on the next whole measure of the song, so that room
  downbeats stay on the music's downbeats.
- **FR-006** When room 2 is cleared, the victory screen shows: beats taken in
  each room, HP remaining, total gold, and the number of Perfect, Good and Miss
  grades over the whole run. From there the player returns to the title screen.
- **FR-007** When the player's HP reaches 0, the run ends immediately and the
  defeat screen shows the same statistics as FR-006, counted up to that beat.
  It offers **Retry**, which starts a new run from room 1, and **Title**.
- **FR-008** Pressing Escape during a room pauses it. The music and the beat
  clock stop, and no beat resolves while paused. Resuming plays a one-measure
  count-in (`beat-and-timing` FR-003) before the next beat. The next beat moves
  by whole measures, so room downbeats stay on the music's downbeats. A charge
  in progress (`combat` FR-014) survives the pause only if its arrow is still
  held on resume; otherwise it is lost.
- **FR-009** During a room, all of the following are visible at once without
  scrolling, in a 1280×720 window: the grid with every unit, every enemy's
  telegraph, the four hand slots with their key labels (1–4) and the selected
  slot highlighted, the player's HP and block, each enemy's HP, the Groove tier
  and streak progress, gold, the current beat within the measure, and the grade
  of the last beat.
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
- offbeat or syncopation cards, combo chains and Rest cards;
- adaptive music layers driven by Groove;
- meta-progression and unlocks;
- the turn-based accessibility mode with no timing requirement;
- gamepad input, remapping, saved settings (calibration lasts for the session),
  localisation;
- shipping builds for anything other than the development machine (macOS).

## Success Metrics

- The acceptance playthrough of room 1 (`basement-encounters` FR-004)
  passes as an automated test, beat for beat.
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
- Gold has no use in the demo. Is showing it enough to make Groove matter, or
  does Groove need a visible effect inside the fight?
