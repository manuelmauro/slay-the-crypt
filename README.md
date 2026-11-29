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

Each turn is one measure. First you **compose**: the enemies' notes are
already on the eight-slot staff, and you place cards around them. Nothing is
timed. Then you **perform**: after a count-in, play your notes with J and
parry the enemies' with F.

| Key          | While composing                       | While performing        |
|--------------|---------------------------------------|-------------------------|
| 1–5          | Place that card at the cursor         |                         |
| Left / Right | Move the cursor                       |                         |
| Up / Down    | Change the target of the card there   |                         |
| Backspace    | Take the card there back              |                         |
| Enter        | Play the measure                      |                         |
| J            |                                       | Play your notes         |
| F            |                                       | Parry enemy notes       |
| Esc          | Pause                                 | Pause; resuming counts you back in |

A card lands on its last note. A Miss fails only that card. If every note so
far was clean, your last card is a finisher and adds 3. A Perfect parry blocks the hit and counters for 2, a Good one
halves it. Perfect timing is ±40 ms and Good ±100 ms. A clean measure raises
your Groove, which adds damage to your attacks, and losing HP resets it.

## Layout

- `crates/crypt-core`: the rules, timing and content. No Bevy, fully tested.
- `src/`: the Bevy shell, with the beat clock, input, screens and procedural
  assets.
- `docs/prd`, `docs/adr`: the specification and the decisions (`arkouda list -l`).

`just ci` runs fmt, clippy, the tests, `arkouda check` and `skilo check`.
