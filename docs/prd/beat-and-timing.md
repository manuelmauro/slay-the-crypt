---
type: Product Requirements Document
title: Beat and Timing
description: The music sets the beat; every beat accepts one player action graded Perfect, Good or Miss against calibrated timing windows.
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

The game asks the player to act on the beat, so the beat has to be exact and
the judgement of each press has to feel fair. Timing that feels unfair is the
fastest way to lose a player in a rhythm game. Audio output and displays both
add latency that varies between machines, so the game cannot assume that a
press heard and seen as "on the beat" arrives on the beat.

## Approach

The music is the clock (`audio-playback-is-the-beat-clock`). Beats are
numbered from the first measure after a count-in. Each beat has a timing
window, takes at most one action input, and resolves exactly once: on its
input, or as a Miss when its window closes. Two calibration offsets, one for
input and one for visuals, absorb each machine's latency.

## Requirements

### The beat

- **FR-001** The demo song plays at **90 BPM in 4/4**, so beats are
  666.67 ms apart. The song's data states the song time of its first beat.
- **FR-002** Action beats are numbered from 1 within each room. Beat *n* falls
  in measure ⌈*n*/4⌉, at position ((*n* − 1) mod 4) + 1 within that measure.
  Position 1 is the **downbeat**. The time of every beat follows from the time
  of beat 1 and the tempo. It is never accumulated from frame times.
- **FR-003** A **count-in** is one measure of four beats. It plays before beat 1
  of each room and after resuming from pause. During a count-in the screen
  counts 4, 3, 2, 1 on its beats, telegraphs are visible, targeting works,
  and action inputs are ignored: they are neither judged nor counted as Misses.
  No unit acts on a count-in beat.
- **FR-004** The song loops seamlessly. Its loop length is a whole number of
  measures, and beat numbering continues across loops.

### Judging

- **FR-005** Action inputs are the slot keys 1–4 and Space, pressed, and the
  release of a held slot key during a charge (`combat` FR-014). Left and Right
  choose the target (`combat` FR-005). They are never judged and never cause a
  Miss.
- **FR-006** Each action beat *n*, at time *tₙ*, has a **window**
  [*tₙ* − 100 ms, *tₙ* + 100 ms], compared against calibrated input time
  (FR-010). The first action input inside the window is that beat's input. Its
  grade is **Perfect** if |*t* − *tₙ*| ≤ 40 ms, and otherwise **Good**. Both
  bounds are inclusive.
- **FR-007** Any later action input inside a window that already has an input
  is ignored.
- **FR-008** An action input outside every window is assigned to the beat
  nearest in time. If that beat has not resolved yet, it resolves immediately
  as a **Miss** and accepts no further input. If it has already resolved, the
  input is ignored.
- **FR-009** A beat resolves when it receives its input, or when its window
  closes without one, in which case it is a **Miss**. Each beat resolves exactly
  once, in order, and the game resolves the beat (`combat` FR-006) at that
  moment.

### Calibration and feedback

- **FR-010** **Input offset.** Calibrated input time = song time at the press −
  input offset. The input offset is in milliseconds, ranges from −200 to +200,
  and defaults to 0.
- **FR-011** **Input calibration screen.** A click plays on every beat at
  90 BPM. After a one-measure count-in, the player presses Space on the next
  eight beats. The proposed offset is the median of (press time − beat time)
  over those eight presses. Presses more than 300 ms from any beat are left
  out, and if fewer than six remain, the screen asks the player to try again.
  The player accepts the proposal or retries.
- **FR-012** **Visual offset.** The calibration screen also offers a visual
  offset, from −100 to +100 ms in 5 ms steps, which shifts when beat-synced
  visuals are drawn relative to the music. A pulsing marker flashes with the
  click so the player can line them up by eye. It never changes judging.
- **FR-013** A beat indicator pulses on every beat, including count-in beats.
  The downbeat pulse is visibly distinct from the others.
- **FR-014** When a beat resolves, its grade (Perfect, Good or Miss) appears
  next to the player's HP for at least 300 ms.

## Non-Goals

- tempo changes, swing, half-beats, and time signatures other than 4/4;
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

- Should the reshuffle beat (`combat` FR-008) and charge-hold beats be
  signalled distinctly on the beat indicator?
