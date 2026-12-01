---
type: Product Requirements Document
title: Beat and Timing
description: The music sets the beat; during a performance every note on the staff is judged Perfect, Good or Miss against calibrated timing windows.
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

The game asks the player to play each turn they compose in time, so the
beat has to be exact and the judgement of each press has to feel fair. Timing that feels unfair is the
fastest way to lose a player in a rhythm game. Audio output and displays both
add latency that varies between machines, so the game cannot assume that a
press heard and seen as "on the beat" arrives on the beat.

The pace has to be playable too. With a slot on every eighth note, a
playtester found hitting both a beat and the "and" after it too hardcore at
70 to 90 BPM, so each slot is a quarter note: the song keeps its tempo and
the player hits at most once per beat, half the earlier rate.

## Approach

The music is the clock (`audio-playback-is-the-beat-clock`), and it never
stops during a room: it keeps looping while the player composes. Each
performance starts on a whole measure of the song after a count-in and lasts
two measures, one beat per slot of the staff. Every note
on the staff has a timing window, takes at most one press of its key, and is
judged exactly once: on its press, or as a Miss when its window closes. Two
calibration offsets, one for input and one for visuals, absorb each machine's
latency.

## Requirements

### The beat

- **FR-001** The demo song is in 4/4 and plays at the chosen **tempo**: 70, 80
  or 90 BPM, chosen on the title screen and kept for the session (`demo`
  FR-001). The default is 80 BPM, so beats are 750 ms apart. The tempo never
  changes during a room. The song's data states the song time of its first
  beat.
- **FR-002** A performance starts on a downbeat of the song and lasts the
  staff's two measures (eight beats). Slot *s* of the staff (`combat` FR-004)
  falls (*s* − 1) beats (quarter notes) after that downbeat, so at 80 BPM the
  eight slots are 750 ms apart. The time of every slot follows from the
  performance's start and the tempo. It is never accumulated from frame
  times.
- **FR-003** When the player ends the composing phase, the **count-in** starts
  on the song's next downbeat: one measure of four beats, then the
  performance. During the count-in the screen counts 4, 3, 2, 1 on its beats,
  and hit and parry presses are ignored: they are neither judged nor counted as
  Misses. A count-in also plays when a performance resumes from pause.
- **FR-004** The song loops seamlessly. Its loop length is a whole number of
  measures, and beat numbering continues across loops.

### Judging

- **FR-005** During a performance there are two judged keys: **J** is the hit
  key, which plays the player's notes, and **F** is the parry key, which
  answers enemy notes (`combat` FR-010). Each key is judged only against the
  notes it plays. No other key is judged, and keys pressed while composing are
  never judged.
- **FR-006** Each judged note at time *t*ₙ has a **window**
  [*t*ₙ − 100 ms, *t*ₙ + 100 ms], compared against calibrated input time
  (FR-010). The first press of the note's key inside the window is its input.
  Its grade is **Perfect** if |*t* − *t*ₙ| ≤ 40 ms, and otherwise **Good**.
  Both bounds are inclusive.
- **FR-007** Any later press of the same key inside a window whose note has
  already been judged is ignored.
- **FR-008** A press outside every window of its key's notes is assigned to the
  nearest of those notes in time. If that note has not been judged yet, it is
  judged a **Miss** at once and accepts no further input. If it has already
  been judged, or there is none, the press is ignored. So mashing the hit key
  fails cards.
- **FR-009** A note is judged when it receives its input, or when its window
  closes without one, in which case it is a **Miss**. Each note is judged
  exactly once, and the game resolves it (`combat` FR-011, FR-012) at that
  moment. Notes are resolved in time order.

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
- **FR-013** A beat indicator pulses on every beat of the song, while
  composing too. The downbeat pulse is visibly distinct from the others.
- **FR-014** When a note is judged, its grade (Perfect, Good or Miss) appears
  on that note on the staff for at least 300 ms.
- **FR-015** **Timing cues.** During a performance, all drawn at visual time
  (FR-012):
  - a **playhead** line sweeps continuously across the staff at the song's
    speed, crossing each slot's centre at that slot's time;
  - each note still to be judged **fills** from the bottom over the beat
    before its time, and is exactly full at its time;
  - each note shows the key that plays it, **J** or **F**, in its owner's
    colour. A note that cannot be parried shows no key.

## Non-Goals

- tempo changes during a room, swing, notes shorter than a quarter note, and time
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
  windows of ±100 ms never overlap. Faster songs or shorter notes would need a rule for overlapping
  windows.
