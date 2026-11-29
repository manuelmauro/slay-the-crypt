# slay-the-crypt

A rhythm deckbuilder demo built with [Bevy](https://bevy.org). The music runs
constantly, and you can play one card per beat.

## Play

```sh
just dev       # run with dynamic linking for fast rebuilds
just release   # build an optimised binary
```

From the title screen, **Calibrate** once per session to set your input and
visual offsets, then **Start**.

| Key            | Does                                                                   |
|----------------|------------------------------------------------------------------------|
| 1–4            | On the beat: play the card in that slot. Attacks hit the target        |
| Left / Right   | Choose the target. Free at any time, never judged                      |
| Space          | On the beat: rest                                                      |
| Hold 1–4       | Snare Roll: press on a beat, hold through the next, release on the third |
| Esc            | Pause. Resuming counts you back in                                     |

Each enemy shows what it does next and how many beats until it hits. Your card
lands first on each beat, then the enemies act. Block and evade last until the
end of the measure.

Perfect timing (±40 ms) adds the card's bonus. Good timing is within ±100 ms.
Any other press, or no press at all, is a Miss. Four clean beats in a row
raise your Groove, and losing HP resets it.

## Layout

- `crates/crypt-core`: the rules, timing and content. No Bevy, fully tested.
- `src/`: the Bevy shell, with the beat clock, input, screens and procedural
  assets.
- `docs/prd`, `docs/adr`: the specification and the decisions (`arkouda list -l`).

`just ci` runs fmt, clippy, the tests, `arkouda check` and `skilo check`.
