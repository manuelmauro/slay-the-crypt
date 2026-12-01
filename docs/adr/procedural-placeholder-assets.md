---
type: Architecture Decision Record
title: Procedural Placeholder Assets
description: The demo's music, calibration click, sprites and icons are generated in code at startup, so the repository holds no binary assets yet.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:44:50Z
status: draft
lifecycle: proposed
deciders: []
---

# Procedural Placeholder Assets

## Status

Proposed

## Context

The demo needs a song at exactly each tempo a room can have (70 to 120 BPM
in steps of 10, `beat-and-timing` FR-001), a calibration click at each tempo
it offers, sprites for the
player and three enemies, and icons for five cards and seven enemy intents
(`demo` FR-010). There is no artist or composer yet. Hand-made placeholder
files would need tooling to edit, would bloat the repository with binaries
that are thrown away later, and an audio file whose beats drift even slightly
from the grid would break `beat-and-timing` FR-002.

## Decision

- The song and the click are synthesised at startup in `src/audio.rs` and handed
  to `bevy_audio` as in-memory 16-bit mono WAV data. This needs Bevy's `wav`
  feature.
- The song is eight measures in A minor at 46.2 kHz, synthesised once for each
  room tempo, as two parts of the same length that loop together: the kit (kick and
  snare) and the band (bass, melody and hi-hats), so the kit can be turned down
  during a performance (`staff-sounds` FR-006, FR-007). The sample rate is 46.2 kHz, not 44.1 kHz, so that a beat is a whole
  number of samples at every room tempo (at 44.1 kHz, 110 BPM is not): at 70,
  80, 90, 100, 110 and 120 BPM a beat is exactly 39 600, 34 650, 30 800,
  27 720, 25 200 and 23 100 samples, and every beat's onset is its first sample, so song time and
  the beat grid agree exactly. The song loops seamlessly.
- The card voices, the enemies' hit sounds, the parry clang, the Miss thud and
  the finisher crash (`staff-sounds`) are short one-shot sounds synthesised at
  startup the same way.
- Sprites and icons are text bitmaps in `src/art.rs`, one character per pixel,
  turned into nearest-sampled images at startup. Arrow icons are rotations of
  one bitmap.
- Tests check that a beat is a whole number of samples, that the song is a whole
  number of measures, that each beat starts with its onset, and that every bitmap
  is rectangular with known colours.

## Consequences

- The repository holds no binary assets, and the placeholder content is
  reviewed as code.
- Startup synthesises 16 to 27 seconds of audio per part for each of six
  tempos, plus a click for each of the three offered tempos and a dozen
  one-shots, which takes a fraction of a second.
- The kit and the band are two sinks started on the same frame. They are
  expected to stay together because the mixer advances them sample by sample;
  if they drift audibly, the kit is restarted in step with the band at each
  loop.
- Real music and art replace these through `bevy_asset` in a later ADR. The
  song's onset-on-the-grid property becomes a requirement on the composer's
  files.
