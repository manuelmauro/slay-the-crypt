# slay-the-crypt

A rhythm deckbuilder demo built with [Bevy](https://bevy.org). The music runs
constantly, you play at most one note per beat, and each room is faster than
the last. It plays with the keyboard or a gamepad.

![Composing a turn around the Bat's Swoop and the Skeleton's Strike](docs/screenshots/compose.png)

| | |
|---|---|
| ![Performing the turn in time](docs/screenshots/perform.png) | ![The Bone Drummer's call and its answer slots](docs/screenshots/boss.png) |
| ![A card reward after a room](docs/screenshots/reward.png) | ![The How to Play guide](docs/screenshots/how-to-play.png) |

## Play

Play it in the browser on [itch.io](https://gedl.itch.io/slay-the-crypt) or
[GitHub Pages](https://manuelmauro.github.io/slay-the-crypt/) (built from
`main` on every push), or build it yourself:

```sh
just dev       # run with dynamic linking for fast rebuilds
just release   # build an optimised binary
```

From the title screen, **Calibrate** once per session to set your input and
visual offsets, pick a **Tempo** for room 1 (70, 80 or 90 BPM; 80 by
default), then **Start**. Each later room is 10 BPM faster, so a run started
at 80 BPM plays at 80, 90, 100 and 110, and the song starts over at the new
tempo. The first Start of a session opens **How to Play**, six pages that
explain the whole game, its enemies included; it is on the title screen too.

Each turn is two measures, one beat per slot. First you **compose**: the enemies' notes are
already on the eight-slot staff, and you place cards around them. Nothing is
timed. Then you **perform**: after a count-in, play each of your notes with
the key of its card's colour and parry the enemies' notes with Space.

Every card has a colour, and each colour its own key. The starter deck has
two; reward cards add the other two, and a reward that brings a new colour
says so. Pressing another colour's key on a note is a Miss.

| Colour | Cards           | Key | Gamepad (Xbox names) |
|--------|-----------------|-----|----------------------|
| Red    | starter attacks | J   | B                    |
| Blue   | starter skills  | F   | X                    |
| Yellow | reward attacks  | K   | Y                    |
| Green  | reward skills   | D   | A                    |
| Parry  | enemy notes     | Space | LB, RB, LT or RT   |

| Action                              | Key          | Gamepad        |
|-------------------------------------|--------------|----------------|
| Pick a card in the hand             | 1–5 places it at once | LB / RB, then A places it |
| Move the cursor                     | Left / Right | D-pad left / right |
| Change the target of the card there | Up / Down    | D-pad up / down |
| Take the card there back            | Backspace    | B              |
| Hear the staff as written, unjudged | Space        | X              |
| Play the staff                      | Enter        | Y              |
| Pause (resuming counts you back in) | Esc          | Start          |

On the menus, the guide and calibration the D-pad is the arrow keys, A is
Enter, B is Escape and X is R; calibration is tapped with Space or A and
accepted with Enter or Start. After a gamepad press the screen names the
gamepad's buttons instead of keys.

You start with ten basic cards. After each cleared room you take one of three
cards into your deck (keys 1-3, or the arrows or D-pad and Enter or A;
Backspace or B skips), one from each style:
**Groove** cards grow with clean play, **Syncopation** cards live on the even
beats and in the silences, and **Control** cards cancel, move and punish the
enemies' notes. Many care where they sit: Rimshot only fits on an even
beat, Ghost Note boosts the card right after it, Breath hits harder after a
silence, and Cymbal Choke cancels the enemy note right after it. The deck you
built is listed at the end of the run.

A run is three rooms of The Basement and its boss. In room 2 an Echo Wisp
strikes just after your first note, wherever you put it. Room 3 brings back
the Bat, the Skeleton and the Slime with their attacks bunched together.
The Bone Drummer plays a call on the first half of the staff: play it
back on the second half (a call on 1 and 3 is answered on 5 and 7, and
nothing else there) to hit it for 8, or take its drum solo. Below half HP
its calls get longer and its solo harder. Beat it to win.

A card lands on its last note. A Miss fails only that card. If every note so
far was clean, your last card is a finisher and adds 3. A Perfect parry blocks the hit and counters for 2, a Good one
halves it. Perfect timing is ±40 ms and Good ±100 ms. While you perform, a line
sweeps across the staff, each coming note fills up and is full exactly on its
beat, and each note shows its key in its colour. Every card has its own drum sound, so
what you compose is a drum part you then play over the band, whose own kick
and snare step back while you perform. A clean turn raises
your Groove, which adds damage to your attacks, and losing HP resets it.

On screen a slot is named by its count, 1 to 8. Every enemy note
names its owner, and each enemy's panel says how to answer its moves: parry
it, or block it. While composing, the panel on the right describes whatever is
under the cursor: what a Perfect parry, a Good one or a Miss would do to you,
what a card's note does, or what an opening or an answer slot is for.

## Layout

- `crates/crypt-core`: the rules, timing and content. No Bevy, fully tested.
- `src/`: the Bevy shell, with the beat clock, input, screens and procedural
  assets.
- `docs/prd`, `docs/adr`: the specification and the decisions (`arkouda list -l`).

`just ci` runs fmt, clippy, the tests, `arkouda check` and `skilo check`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
