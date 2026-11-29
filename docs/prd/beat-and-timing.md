---
type: Product Requirements Document
title: Beat and Timing
description: The music sets the beat; every round is two preview bars and two execution bars, and during the execution every press is judged Perfect, Good or Miss against calibrated timing windows.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: draft
owner: []
decisions:
  - audio-playback-is-the-beat-clock
  - judge-input-at-frame-time
---

# Beat and Timing

## Status

Draft

## Problem

The game asks the player to answer each round in time, so the
beat has to be exact and the judgement of each press has to feel fair. Timing that feels unfair is the
fastest way to lose a player in a rhythm game. Audio output and displays both
add latency that varies between machines, so the game cannot assume that a
press heard and seen as "on the beat" arrives on the beat.

## Approach

The music is the clock (`audio-playback-is-the-beat-clock`), and it never
stops during a room. Rounds of four bars follow each other on the song's bars
with no gap: two bars of preview, two of execution. Every slot of the
execution has a timing window and takes at most one press; enemy notes are
judged exactly once, on their press or as a Miss when their window closes.
Two calibration offsets, one for input and one for visuals, absorb each
machine's latency.

## Requirements

### The beat

- **FR-001** The demo song is in 4/4 and plays at the chosen **tempo**: 70, 80
  or 90 BPM, chosen on the title screen and kept for the session (`demo`
  FR-001). The default is 80 BPM, so beats are 750 ms apart. The tempo never
  changes during a room. The song's data states the song time of its first
  beat.
- **FR-002** A round (`combat` FR-003) starts on the first beat of a bar of
  the song and lasts four bars. Its execution starts 8 beats after the round,
  and slot *s* of the timeline (`combat` FR-004) falls (*s* − 1) beats after
  that, so slots are 750 ms apart at 80 BPM. During the preview, slot *s* is
  revealed (*s* − 1) beats after the round starts. The time of every slot
  follows from the round's start and the tempo. It is never accumulated from
  frame times.
- **FR-003** The first round of a room starts on the song's next bar after the
  room begins, and each later round starts on the bar after the previous one's
  execution ends. The preview is the only lead-in: there is no separate
  count-in. Card keys and Space pressed during the preview are ignored: they
  are neither judged nor counted as Misses. When a room resumes from pause
  (`demo` FR-008), the current round restarts at the next bar from the start of
  its preview; slots already judged stay judged.
- **FR-004** The song loops seamlessly. Its loop length is a whole number of
  measures, and beat numbering continues across loops.

### Judging

- **FR-005** During the execution there are five judged keys: the **card
  keys** D, F, J and K, which fire the cards in hand on open slots, and
  **Space**, the parry key, which answers enemy notes (`combat` FR-009,
  FR-011). Card keys are judged only against open slots, and Space only
  against enemy notes that can be parried. No other key is judged.
- **FR-006** Each slot at time *t*ₙ has a **window**
  [*t*ₙ − 100 ms, *t*ₙ + 100 ms], compared against calibrated input time
  (FR-010). The first press of a key judged on that slot inside the window
  is its input.
  Its grade is **Perfect** if |*t* − *t*ₙ| ≤ 40 ms, and otherwise **Good**.
  Both bounds are inclusive.
- **FR-007** Any later press inside a window whose slot has already been
  judged is ignored, whichever card key it is.
- **FR-008** A press outside every window of the slots its key is judged on is
  assigned to the nearest of those slots in time. If that slot has not been
  judged yet, it is judged a **Miss** at once and accepts no further input: on
  an open slot no card fires there. If it has already been judged, or there is
  none, the press is ignored. So mashing card keys spends open slots for
  nothing.
- **FR-009** An enemy note is judged when it receives its input, or when its
  window closes without one, in which case it is a **Miss**. An open slot is
  judged when it receives its input; if its window closes without one, it is a
  **rest** and is not judged. Each slot is resolved exactly once (`combat`
  FR-009, FR-011), in time order.

### Calibration and feedback

- **FR-010** **Input offset.** Calibrated input time = song time at the press −
  input offset. The input offset is in milliseconds, ranges from −200 to +200,
  and defaults to 0.
- **FR-011** **Input calibration screen.** A click plays on every beat at the
  chosen tempo. After a one-measure count-in, the player presses Space on the next
  eight beats. The proposed offset is the median of (press time − beat time)
  over those eight presses. Presses more than 300 ms from any beat are left
  out, and if fewer than six remain, the screen asks the player to try again.
  The player accepts the proposal or retries.
- **FR-012** **Visual offset.** The calibration screen also offers a visual
  offset, from −100 to +100 ms in 5 ms steps, which shifts when beat-synced
  visuals are drawn relative to the music. A pulsing marker flashes with the
  click so the player can line them up by eye. It never changes judging.
- **FR-013** A beat indicator pulses on every beat of the song, in the
  preview too. The pulse on the first beat of a bar is visibly distinct from
  the others.
- **FR-014** When a slot is judged, its grade (Perfect, Good or Miss) appears
  on that slot of the timeline for at least 300 ms.
- **FR-015** **Timing cues**, all drawn at visual time (FR-012):
  - a **playhead** line sweeps continuously across the timeline at the song's
    speed, crossing each slot's centre at that slot's time: in the preview at
    its reveal time, in the execution at its play time;
  - during the execution, each slot still to be played **fills** from the
    bottom over the beat before its time, and is exactly full at its time;
  - each enemy note shows **SPACE** in the enemy's colour; a note that cannot
    be parried shows no key. Each open slot shows that any card key fires
    there.

## Non-Goals

- tempo changes during a room, swing, slots shorter than a beat, and time
  signatures other than 4/4;
- automatic latency detection, and per-device calibration profiles;
- keeping calibration between sessions.

## Success Metrics

- Unit tests cover the window bounds (exactly ±40 ms, ±100 ms and one
  millisecond past each), FR-007 and FR-008, and the input offset. They run
  against a synthetic clock.
- On the development machine, when a test harness injects presses at exact beat
  times, at least 95 % of them are graded Perfect.
- After calibrating, playtesters' median absolute timing error is under 60 ms.

## Open Questions

- Slots are at least 667 ms apart at the fastest tempo, 90 BPM, so two
  windows of ±100 ms never overlap. Is that too sparse to feel like playing,
  and would eighth-note slots be worth the extra density?
