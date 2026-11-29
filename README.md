# slay-the-crypt

A rhythm deckbuilder demo built with [Bevy](https://bevy.org). The music runs
constantly: you read the enemies' attacks, then answer them on the beat.

## Play

```sh
just dev       # run with dynamic linking for fast rebuilds
just release   # build an optimised binary
```

From the title screen, **Calibrate** once per session to set your input and
visual offsets, pick a **Tempo** (70, 80 or 90 BPM; 80 by default), then
**Start**.

Each round is four bars. For the first two, the **preview**, a playhead
sweeps the eight-slot timeline and reveals the enemies' attacks one beat at a
time, with a sound for each, and the open slots between them. Nothing can be
played yet. For the next two, the **execution**, the playhead sweeps the same
slots live: fire a card from your hand on each open slot by pressing its key
on the beat, and parry the attacks with Space.

| Key        | What it does                                           |
|------------|--------------------------------------------------------|
| D F J K    | Fire the card on that key, on an open slot             |
| Space      | Parry an enemy attack                                  |
| Tab        | Focus an enemy for your attacks, or back to automatic  |
| Esc        | Pause; resuming restarts the round from its preview    |

You're dealt four new cards every round, and each can be fired as often as you
like, one per open slot. A press off the beat spends that slot and nothing
fires; a slot you leave alone is a harmless rest. Attacks hit the leftmost
enemy that isn't airborne, so they skip the Bat until it lands, the beat after
each Swoop. Kick Drum on a downbeat (beat 1 of either bar) staggers its target,
pushing its later attacks a beat back, or off the end. A card fired on slot 8
of a clean round is a finisher and adds 3.

A Perfect parry blocks the hit and counters for 2, a Good one halves it.
Perfect timing is ±40 ms and Good ±100 ms. Each slot fills up over the beat
before it and is full exactly on time. A clean round raises your Groove, which
adds damage to your attacks, and losing HP resets it.

## Layout

- `crates/crypt-core`: the rules, timing and content. No Bevy, fully tested.
- `src/`: the Bevy shell, with the beat clock, input, screens and procedural
  assets.
- `docs/prd`, `docs/adr`: the specification and the decisions (`arkouda list -l`).

`just ci` runs fmt, clippy, the tests, `arkouda check` and `skilo check`.
