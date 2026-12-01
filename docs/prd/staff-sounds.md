---
type: Product Requirements Document
title: Staff Sounds
description: 'Every note on the staff has a sound: the player''s cards are a drum part played over the song, the enemies'' moves answer it, and a Miss is an audible hole.'
tags: []
generated:
  by: arkouda/0.8.0
  at: 2026-11-29T19:18:59Z
status: draft
lifecycle: draft
owner: []
decisions:
  - procedural-placeholder-assets
  - audio-playback-is-the-beat-clock
---

# Staff Sounds

## Status

Draft

## Problem

The player composes a turn by placing cards on the staff, then performs it
in time (`combat`), but the performance is silent: the song plays, and the
player's presses only change numbers on the screen. Nothing tells the ear that
the staff they wrote is the staff they are playing. Placement matters only
for the rules, and a clean turn feels the same as a sloppy one until the
damage is counted.

The Drummer is a drummer. When the player composes, they should be writing a
drum part, and when they perform, they should hear themselves play it over the
band. A clean turn should sound like a groove they made, and a Miss should
sound like a mistake. That feeling is the game's identity, and no other
deckbuilder has it.

## Approach

Each card has a **voice**, a drum sound that plays on each of its notes when
the note is played. Each enemy move has a sound too, so the enemies' part is
heard. During a performance the song's own kick and snare step back, so the
player's drum part takes their place over the bass, melody and hi-hats. While
composing, the player can **audition** the staff: hear it played once, as
written, over the song, without being judged.

## Requirements

### The player's part

- **FR-001** Each card has a voice, played on each of its notes:

  | Card         | Voice                                   |
  |--------------|-----------------------------------------|
  | Stick Strike | a rim click                             |
  | Guard Roll   | a closed hi-hat                         |
  | Kick Drum    | a kick drum                             |
  | Snare Roll   | a snare drum, on each of its four notes |
  | Drum Fill    | a high tom, then a low tom              |
  | Rimshot      | a sharp rimshot crack                   |
  | Ghost Note   | a quiet snare                           |
  | Breath       | an open hi-hat                          |
  | Cymbal Choke | a cymbal cut short                      |
  | Backbeat     | a snare                                 |
  | Steady Hands | a closed hi-hat                         |
  | Crescendo    | a low tom, a high tom, then a snare     |
  | Lock In      | a kick                                  |
  | Upstroke     | an open hi-hat on each note             |
  | Push         | a rimshot                               |
  | Clave        | a wooden click                          |
  | Sidestick    | a rim click                             |
  | Cowbell      | a cowbell                               |
  | Cross Stick  | a wooden click                          |

- **FR-002** A note's voice plays at the moment the note is judged Perfect or
  Good (`beat-and-timing` FR-006), that is, on the player's press. A Perfect
  note plays at full volume and a Good one slightly softer.
- **FR-003** A note judged a **Miss** plays a short, dull, muted thud instead
  of its voice. The notes a failed card skips (`combat` FR-011) play nothing,
  so the rest of a failed card is an audible hole in the drum part.
- **FR-004** A **finisher** (`combat` FR-023) adds a crash cymbal over its
  voice.

### The enemies' part

- **FR-005** When an enemy note is resolved, a sound plays at that moment:
  - parried **Perfect**: a bright metallic clang;
  - parried **Good**: the same clang, softer;
  - a **Miss**, or an unparryable note landing: the move's own hit sound, a
    screech for the Bat's Swoop, a bony crack for the Skeleton's Strike, a
    wet squelch for SPLAT, a hollow whoosh for the Echo Wisp's Echo and a
    low tom for the Bone Drummer's Call.

### The band

- **FR-006** The song is played as two parts that loop together, sample for
  sample: the **kit**, its kick and snare, and the **band**, its bass, melody
  and hi-hats. The song clock follows the band (`audio-playback-is-the-beat-clock`).
- **FR-007** During a performance, from the start of its count-in until the
  end of the performance, the kit plays at 30 % volume, so the player's drum part
  stands out without losing the beat. At other times, it plays at full volume.

### Audition

- **FR-008** While composing, **Space** (X on a gamepad, `demo` FR-012)
  auditions the staff: on the song's
  next downbeat, every note on the staff plays its sound at its slot's time,
  one beat per slot as in a performance (`beat-and-timing` FR-002), the
  player's cards with their voices (FR-001) and the enemies' notes with their
  hit sounds (FR-005), once, over the song with the kit at 30 %. Nothing is
  judged and nothing in the fight changes. A playhead sweeps the staff's two
  measures while it plays.
- **FR-009** Changing the staff during an audition (placing, removing or
  retargeting a card), pressing Space or X again, or ending the composing phase
  stops the audition at once.
- **FR-010** At the end of a performance against the Bone Drummer
  (`basement-enemies` FR-006), an answered call sounds a crash, and an
  unanswered one the snare hit of its drum solo.

## Non-Goals

- sounds quantised to the slot's time during a performance. Voices play on
  the press, so the player hears their own timing;
- Groove adding or removing layers of the song;
- a mixer, volume settings, or muting individual parts;
- recorded samples. Every sound is synthesised (`procedural-placeholder-assets`).

## Success Metrics

- Every card, every judgement and every enemy outcome maps to its sound in a
  unit test, and each voice is distinct from the others.
- The kit and band parts have the same length in samples at every tempo, and
  together match the song as it plays today.
- In playtests, players describe a turn by how it sounded, not only by the
  damage it did.
- In playtests, most players audition at least one turn without being told
  to.

## Open Questions

- Should the voice play at the press, or at the slot's time when the press is
  within the window? Playing at the press is honest about timing, but a Good
  press then sounds slightly off the beat.
- Is 30 % the right level for the kit, or should it drop out entirely?
- Should a parried enemy note also play the enemy's move sound, quieter, so
  the enemy's part is always heard?
