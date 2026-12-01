---
type: Architecture Decision Record
title: Judge Input At Frame Time
description: Bevy key events carry no timestamps, so an input is judged at the conductor time of the frame that received it, and the game runs uncapped to keep that error small.
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-28T23:00:39Z
status: draft
lifecycle: proposed
deciders: []
---

# Judge Input At Frame Time

## Status

Proposed

## Context

The Perfect window is ±40 ms (`beat-and-timing` FR-006). Bevy 0.20's
`KeyboardInput` message carries the key, its state, the logical key, the text,
`repeat` and the window, but no timestamp, and winit doesn't supply one either.
The game only learns about a press on the next frame update, so the press time
is known only to within one frame: up to 16.7 ms late at 60 fps, which is
40 % of the Perfect window. Reading input on a separate thread, outside winit,
would add a platform-specific input path to a demo that runs on one machine.

## Decision

- An action input is judged at the calibrated song time (`audio-playback-is-the-beat-clock`)
  of the frame whose update received it. All inputs from one frame share that
  time.
- The judging system runs in `PreUpdate`, right after Bevy's input systems, so
  the delay between receiving a press and judging it is as short as possible.
- The demo window uses `PresentMode::AutoNoVsync`, so the frame rate is not
  capped at the display's refresh rate and the frame error stays small.
- Key-repeat messages (`repeat == true`) are never action inputs.
- Gamepad buttons (`demo` FR-012) are judged the same way: Bevy's
  `GamepadButtonStateChangedEvent` carries no timestamp either, so a button
  press is judged at the song time of the frame that received it, alongside
  that frame's key presses.

## Consequences

- The average half-frame of lag is a constant bias, and calibration's input
  offset absorbs it. What remains is up to one frame of jitter.
- Running uncapped costs power and may tear. That is acceptable for the demo,
  and it is revisited if playtests show tearing.
- `beat-and-timing`'s success metric of 95 % Perfect for presses injected at
  exact beat times is the check on this decision. If it fails, the options are
  a frame-rate floor or a timestamped input path, recorded in a new ADR.
