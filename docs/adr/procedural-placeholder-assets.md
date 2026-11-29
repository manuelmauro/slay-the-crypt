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

The demo needs a song at exactly each tempo it offers, a calibration click, sprites for the
player and three enemies, and icons for five cards and seven enemy intents
(`demo` FR-010). There is no artist or composer yet. Hand-made placeholder
files would need tooling to edit, would bloat the repository with binaries
that are thrown away later, and an audio file whose beats drift even slightly
from the grid would break `beat-and-timing` FR-002.

## Decision

- The song and the click are synthesised at startup in `src/audio.rs` and handed
  to `bevy_audio` as in-memory 16-bit mono WAV data. This needs Bevy's `wav`
  feature.
- The song is eight measures in A minor at 44.1 kHz, synthesised once for each
  tempo. At 70, 80 and 90 BPM a beat is exactly 37 800, 33 075 and 29 400
  samples, and every beat's onset is its first sample, so song time and
  the beat grid agree exactly. The song loops seamlessly.
- Sprites and icons are text bitmaps in `src/art.rs`, one character per pixel,
  turned into nearest-sampled images at startup. Arrow icons are rotations of
  one bitmap.
- Tests check that a beat is a whole number of samples, that the song is a whole
  number of measures, that each beat starts with its onset, and that every bitmap
  is rectangular with known colours.

## Consequences

- The repository holds no binary assets, and the placeholder content is
  reviewed as code.
- Startup synthesises about 21 seconds of audio, which takes a fraction of a
  second.
- Real music and art replace these through `bevy_asset` in a later ADR. The
  song's onset-on-the-grid property becomes a requirement on the composer's
  files.
