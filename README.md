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

| Key        | Does                                                                     |
|------------|--------------------------------------------------------------------------|
| 1–4        | Select a card. Selecting is free and is never judged                     |
| Arrows     | On the beat: attack with the selected card, move, or play a move card    |
| Space      | On the beat: play the selected skill, or rest                            |
| Hold arrow | Charge cards: press on a beat, hold through the next, release on the third |
| Esc        | Pause. Resuming counts you back in                                       |

Perfect timing (±40 ms) adds the card's bonus. Good timing is within ±100 ms.
Any other press, or no press at all, is a Miss. Four clean beats in a row
raise your Groove, and losing HP resets it.

## Layout

- `crates/crypt-core`: the rules, timing and content. No Bevy, fully tested.
- `src/`: the Bevy shell, with the beat clock, input, screens and procedural
  assets.
- `docs/prd`, `docs/adr`: the specification and the decisions (`arkouda list -l`).

`just ci` runs fmt, clippy, the tests, `arkouda check` and `skilo check`.
