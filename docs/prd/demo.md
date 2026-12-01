---
type: Product Requirements Document
title: Rhythm Deckbuilder Demo
description: 'A playable vertical slice: the Drummer''s deck fighting through three rooms of The Basement and its boss at a tempo that rises each room, taking a card reward between rooms, with calibration, count-in, Groove, victory and defeat.'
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

slay-the-crypt rests on one untested idea: a deckbuilder where **each turn is
two measures of music**. The player composes them by placing cards around
the enemies' notes, then performs them in time, and how well they play decides
what the cards do. Whether that is fun depends on things only a playable build
can show: whether composing reads as a puzzle and not a chore, whether the
performance feels fair and worth getting right, and whether the two halves
feel like one game. Building the run structure, the map or
more characters before answering that would be building on a guess.

Playtests of the first build asked for three things to make the rhythm part
more fun: rooms that get faster as the run goes on, so the difficulty ramps
up; different buttons for different cards ("colours"); and playing with a
controller.

## Approach

A vertical slice with one character, one zone and one song. The Drummer takes
the starter deck (`drummer-starter-deck`) through the three hand-authored
rooms of The Basement and its boss (`basement-encounters`), taking a card
into the deck after each room before the boss (`card-rewards`). The rooms are populated by the zone's
three enemies (`basement-enemies`) and played under the beat rules
(`beat-and-timing`) and the combat rules (`combat`). The demo has a title
screen, a How to Play guide (`onboarding`), a calibration screen and a victory
or defeat screen, and nothing else.

## Requirements

- **FR-001** Launching the game opens a title screen with **Start**, **How
  to Play** (`onboarding` FR-001, FR-002), **Calibrate**, **Tempo**,
  **Display** (FR-011) and **Quit**. Tempo shows the chosen tempo and how
  much each room adds, as "Tempo: 80 BPM, +10 a room", and steps through 70,
  80 and 90 BPM with Left and Right, or Enter (`beat-and-timing` FR-001).
- **FR-002** **Calibrate** opens the calibration screen (`beat-and-timing`
  FR-010, FR-011) and returns to the title screen when it is done.
- **FR-003** **Start** begins a run. A run is room 1, room 2, room 3 and the
  boss room of `basement-encounters`, in that order, with a card reward
  after each room but the boss's (`card-rewards` FR-003). Room 1 is at the
  chosen tempo and each later room 10 BPM faster, so a run started at 80 BPM
  plays its rooms at 80, 90, 100 and 110 BPM (`beat-and-timing` FR-001,
  FR-004). The run is won only by defeating the boss.
- **FR-004** At the start of each room, the run's deck (`card-rewards` FR-001)
  is shuffled (`combat` FR-005), block is 0, Groove is ×1, and the first
  turn's composing phase begins.
  HP is 30 at the start of room 1 and carries over unchanged into each
  later room.
- **FR-005** When a room is cleared or the player is defeated, the rest of
  that performance still plays: the playhead runs to the end of the staff, a banner
  over the staff says **ROOM CLEARED** with the gold gained, or **DEFEATED**,
  and the player's cards still on the staff are shown dimmed and have no
  effect. Keys other than pause (FR-008) do nothing until the performance ends. A room
  that ends at the very end of a performance (a boss's call, `combat` FR-014)
  shows its banner for one more measure. Then, after a room before the boss,
  the card reward is offered (`card-rewards` FR-003, FR-004) and the next
  room follows it; after the boss room, the victory screen opens (FR-006); after a defeat, the defeat screen opens (FR-007). The
  music keeps playing throughout.
- **FR-006** When the boss room has been cleared (FR-005), the victory screen
  shows: turns taken in each room reached, HP remaining, total gold, the number of Perfect, Good and Miss
  grades over the whole run, and the deck (`card-rewards` FR-007). From there the player returns to the title screen.
- **FR-007** When the player's HP reaches 0, the run ends: after the performance
  (FR-005), the defeat screen shows the same statistics as FR-006, counted up to that note.
  It offers **Retry**, which starts a new run from room 1, and **Title**.
- **FR-008** Pressing Escape, or Start on a gamepad, during a room pauses it. The music and the clock
  stop, and nothing is judged while paused. Pausing while composing changes
  nothing else. Resuming a performance plays a one-measure count-in
  (`beat-and-timing` FR-003), and the rest of the performance moves by whole
  measures, so every unjudged note keeps its slot.
- **FR-009** During a room, all of the following are visible at once without
  scrolling, in a 1280×720 window: the room's name, the turn and the room's
  tempo (as "The Basement - Room 2 - Turn 1 - 90 BPM"), the row of enemies with their HP and state,
  the staff with every note, rest and placed card, the hand with each card's
  key, the player's HP, block and evade, the Groove tier, gold, the current
  beat within the measure, and the grade of each judged note.
- **FR-010** Every card and enemy action is identified by an icon. Card text is
  at most one short line.

- **FR-011** **Display.** The game runs in a window or fullscreen on the
  display it is on. Display on the title screen shows the current mode and
  Enter switches it; F11 switches it on any screen. Whatever the size of the
  window or display, every screen is scaled uniformly from its 1280×720
  layout to the largest size that fits, centred, so nothing is cut off or
  stretched, and the background fills the rest. Resizing the window, or the
  operating system's own fullscreen, scales it the same way.
- **FR-012** **Gamepad.** Every screen can be played with a gamepad's
  buttons and D-pad, named as on an Xbox pad, as well as the keyboard:
  - performing: B, X, Y and A are the red, blue, yellow and green colour
    keys, any of LB, RB, LT and RT parries (`beat-and-timing` FR-005), and
    Start pauses (FR-008);
  - composing: the D-pad's left and right move the cursor and its up and
    down change the target; LB and RB select a card in the hand, which is
    outlined in white; A places the selected card at the cursor, B takes
    back the card there, X auditions (`staff-sounds` FR-008) and Y ends the
    composing phase;
  - rewards: as `card-rewards` FR-004 says;
  - the menus, the guide and calibration: the D-pad acts as the arrow keys,
    A as Enter and Space, Start as Enter, B as Escape and X as R, except
    that only Enter or Start accepts a calibration proposal (`beat-and-timing`
    FR-011). Their on-screen hints give the button after the key, as in
    "Enter (A)".

  While the last press came from a gamepad, the room's screens name its
  buttons instead of keys: the keys on the staff (`beat-and-timing`
  FR-015), the controls legend, the hints and the reward screen; and the
  hand's selected card is outlined. The press that starts a run, Enter or A
  on a menu, does not reach the room.

## Non-Goals

These ideas are part of the game's direction but are out of the demo:

- the map, and fights, elites, shops, events and rest sites as map nodes;
- card removal, relics and gold spending (gold is earned and shown only);
- characters other than the Drummer, and zones other than The Basement;
- elites, more than one boss, and tempo changes between fight phases;
- the song-length timer and its Encore phase (the song loops for as long as a
  room lasts);
- syncopation cards, combo effects beyond the finisher, and Rest cards;
- adaptive music layers driven by Groove;
- meta-progression and unlocks;
- the turn-based accessibility mode with no timing requirement;
- the gamepad's analog sticks: the D-pad does everything a stick would, and
  this first gamepad build keeps to buttons;
- remapping, saved settings (calibration lasts for the session),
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

- Should a defeat in a later room offer a retry of that room alone?
