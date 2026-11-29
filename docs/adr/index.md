---
okf_version: "0.2"
---

# Architecture Decision Record

## Proposed

* [Audio Playback Is The Beat Clock](audio-playback-is-the-beat-clock.md) - The conductor derives song time from the music sink's playback position, smoothed by frame time, plus the player's calibration offset.
* [Content As Rust Data](content-as-rust-data.md) - For the demo, cards, enemies and rooms are typed Rust definitions, not loaded asset files.
* [Judge Input At Frame Time](judge-input-at-frame-time.md) - Bevy key events carry no timestamps, so an input is judged at the conductor time of the frame that received it, and the game runs uncapped to keep that error small.
* [Procedural Placeholder Assets](procedural-placeholder-assets.md) - The demo's music, calibration click, sprites and icons are generated in code at startup, so the repository holds no binary assets yet.
* [Pure Beat-Stepped Combat Core](pure-beat-stepped-combat-core.md) - Combat rules live in a deterministic, Bevy-free module stepped once per slot; Bevy systems only translate input, time and presentation.
* [Render With Bevy UI](render-with-bevy-ui.md) - The demo draws its enemy row, timeline, hand and HUD entirely with bevy_ui nodes and images, with no 2D sprites, meshes or cameras beyond one Camera2d.

## Accepted

* [Use Bevy](use-bevy.md) - Build the game on Bevy 0.20, with dynamic linking only for local development via just dev.
