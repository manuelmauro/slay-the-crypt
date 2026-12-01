---
type: Architecture Decision Record
title: Audio Playback Is The Beat Clock
description: The conductor derives song time from the music sink's playback position, smoothed by frame time, plus the player's calibration offset.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: proposed
deciders: []
---

# Audio Playback Is The Beat Clock

## Status

Proposed

## Context

Every rule in `beat-and-timing` measures time against the beat, and the beat
is what the player hears. A clock that keeps its own time, such as accumulated
`Time::delta`, drifts away from the audio: frame hitches, audio buffer
underruns and the song looping all move the music without moving that clock.
Over a 3-minute loop, a few milliseconds of drift per second would be larger
than the 40 ms Perfect window.

In Bevy 0.20, `bevy_audio` exposes `AudioSinkPlayback::position()`, the
playback position of a sink, adjusted for its speed. The position comes from
rodio, and it advances in steps of the audio buffer size rather than smoothly,
so reading it directly each frame gives a jittery clock.

## Decision

- A `Conductor` resource owns the room's song time. Each frame it reads the
  music sink's `position()`. When the position has advanced, it moves song time
  towards that position. Between steps it advances song time by the frame's
  delta, never moving it backwards, and snaps to the sink position if the
  difference exceeds 30 ms.
- A loop of the song is detected when `position()` jumps backwards. The
  conductor then adds the loop length, so song time and beat numbering keep
  increasing (`beat-and-timing` FR-004).
- Beat times are computed as `first_beat + (n − 1) · 60 / bpm`, never
  accumulated from frame times.
- Judging uses calibrated input time: song time minus the input offset. Drawing
  beat-synced visuals uses song time plus the visual offset.
- Pausing pauses the sink, and the conductor stops with it.
- Each room has its own tempo (`beat-and-timing` FR-001), so a room that
  starts at a new tempo starts a new song sink at that tempo, and the
  conductor is reset to song time 0 with the new loop length.
- We keep `bevy_audio`. `bevy_kira_audio` is the fallback if the spike below
  shows `bevy_audio`'s position is too coarse or too irregular to smooth.

## Consequences

- The music cannot drift out of sync with the beat, because the music *is* the
  clock.
- The first implementation task was a spike: log `position()` against frame
  time on the development machine. It found that `position()` advances in
  44.9 ms steps (one rodio buffer) and keeps pace with the wall clock. A raw
  reading would be far too coarse for the 40 ms Perfect window, so smoothing is
  required. Each new reading is taken to be half a frame old and pulls the clock
  a fifth of the way towards it. Against the measured steps at 60 fps, the
  smoothed clock stays within 10 ms of the truth (`SongClock` tests). If
  playtests show timing drift, this ADR is superseded by one that adopts
  `bevy_kira_audio`.
- The smoothing is a pure `SongClock` in `crypt-core`, tested with synthetic
  sink positions, and the Bevy `Conductor` has a manual source for tests, so no
  test depends on audio hardware.
- Output latency, the time from `position()` to the sound reaching the
  player's ears, is not measured. The input offset from calibration absorbs it.
