//! The acceptance playthrough of room 1 (basement-encounters FR-004),
//! checked beat for beat against the combat core.

use crate::card::Card::{self, *};
use crate::combat::{Action, BeatInput, Combat, Grade, Outcome};
use crate::content::{PLAYER_MAX_HP, room_1};
use crate::grid::{Dir, Pos};

/// What the board must look like after a beat.
struct Expect {
    player: &'static str,
    hp: u32,
    block: u32,
    /// `(tile, hp)` of each living enemy, in room order.
    enemies: &'static [(&'static str, u32)],
    hand: [Option<Card>; 4],
    tier: u8,
    streak: u8,
}

fn pos(name: &str) -> Pos {
    let mut chars = name.chars();
    let col = chars.next().unwrap();
    let row: u8 = chars.as_str().parse().unwrap();
    Pos::at(col, row)
}

fn check(beat: u32, combat: &Combat, e: &Expect) {
    let p = combat.player();
    assert_eq!(p.pos, pos(e.player), "beat {beat}: player tile");
    assert_eq!(p.hp, e.hp, "beat {beat}: player hp");
    assert_eq!(p.block, e.block, "beat {beat}: player block");
    let enemies: Vec<(Pos, u32)> = combat.enemies().iter().map(|en| (en.pos, en.hp)).collect();
    let want: Vec<(Pos, u32)> = e.enemies.iter().map(|&(t, hp)| (pos(t), hp)).collect();
    assert_eq!(enemies, want, "beat {beat}: enemies");
    assert_eq!(combat.hand(), &e.hand, "beat {beat}: hand");
    assert_eq!(combat.groove().tier(), e.tier, "beat {beat}: groove tier");
    assert_eq!(
        combat.groove().streak(),
        e.streak,
        "beat {beat}: groove streak"
    );
}

fn act(action: Action, grade: Grade) -> BeatInput {
    BeatInput::Act { action, grade }
}

#[test]
fn room_1_acceptance_playthrough() {
    use Action::*;
    use Grade::*;

    let order = vec![
        StickStrike,
        StickStrike,
        GuardRoll,
        KickDrum,
        SnareRoll,
        DrumFill,
        StickStrike,
        GuardRoll,
        StickStrike,
        GuardRoll,
    ];
    let mut c = Combat::with_draw_order(&room_1(), order, PLAYER_MAX_HP);
    assert_eq!(
        c.hand(),
        &[
            Some(StickStrike),
            Some(StickStrike),
            Some(GuardRoll),
            Some(KickDrum)
        ]
    );

    // Each step: the slot to select before the beat (if any), the beat's input,
    // and the state after it.
    let steps: Vec<(Option<usize>, BeatInput, Expect)> = vec![
        // 1: Rest. Bat C3→C4, Skeleton D1→D2.
        (
            None,
            act(Space, Perfect),
            Expect {
                player: "C5",
                hp: 30,
                block: 0,
                enemies: &[("C4", 4), ("D2", 8), ("B3", 6)],
                hand: [
                    Some(StickStrike),
                    Some(StickStrike),
                    Some(GuardRoll),
                    Some(KickDrum),
                ],
                tier: 1,
                streak: 1,
            },
        ),
        // 2: Stick Strike ↑, Perfect: 6 damage kills the Bat. Snare Roll drawn.
        (
            Some(0),
            act(Arrow(Dir::Up), Perfect),
            Expect {
                player: "C5",
                hp: 30,
                block: 0,
                enemies: &[("D2", 8), ("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(StickStrike),
                    Some(GuardRoll),
                    Some(KickDrum),
                ],
                tier: 1,
                streak: 2,
            },
        ),
        // 3: Rest. Skeleton D2→D3, Slime winds up.
        (
            None,
            act(Space, Perfect),
            Expect {
                player: "C5",
                hp: 30,
                block: 0,
                enemies: &[("D3", 8), ("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(StickStrike),
                    Some(GuardRoll),
                    Some(KickDrum),
                ],
                tier: 1,
                streak: 3,
            },
        ),
        // 4: → with nothing selected: move to D5. SPLAT hits nothing. ×2.
        (
            None,
            act(Arrow(Dir::Right), Perfect),
            Expect {
                player: "D5",
                hp: 30,
                block: 0,
                enemies: &[("D3", 8), ("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(StickStrike),
                    Some(GuardRoll),
                    Some(KickDrum),
                ],
                tier: 2,
                streak: 0,
            },
        ),
        // 5: Rest. Skeleton D3→D4.
        (
            None,
            act(Space, Perfect),
            Expect {
                player: "D5",
                hp: 30,
                block: 0,
                enemies: &[("D4", 8), ("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(StickStrike),
                    Some(GuardRoll),
                    Some(KickDrum),
                ],
                tier: 2,
                streak: 1,
            },
        ),
        // 6: Stick Strike ↑, Perfect: Skeleton at 2. Drum Fill drawn.
        (
            Some(1),
            act(Arrow(Dir::Up), Perfect),
            Expect {
                player: "D5",
                hp: 30,
                block: 0,
                enemies: &[("D4", 2), ("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(DrumFill),
                    Some(GuardRoll),
                    Some(KickDrum),
                ],
                tier: 2,
                streak: 2,
            },
        ),
        // 7: Guard Roll, Perfect: 6 block, Skeleton hits for 4, block 2. Strike drawn.
        (
            Some(2),
            act(Space, Perfect),
            Expect {
                player: "D5",
                hp: 30,
                block: 2,
                enemies: &[("D4", 2), ("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(DrumFill),
                    Some(StickStrike),
                    Some(KickDrum),
                ],
                tier: 2,
                streak: 3,
            },
        ),
        // 8: Kick Drum ↑, Good, not a downbeat: 3 damage kills. Guard drawn.
        // Block expires. ×3.
        (
            Some(3),
            act(Arrow(Dir::Up), Good),
            Expect {
                player: "D5",
                hp: 30,
                block: 0,
                enemies: &[("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(DrumFill),
                    Some(StickStrike),
                    Some(GuardRoll),
                ],
                tier: 3,
                streak: 0,
            },
        ),
        // 9: Drum Fill ←, Good: dash D5→B5. Strike drawn.
        (
            Some(1),
            act(Arrow(Dir::Left), Good),
            Expect {
                player: "B5",
                hp: 30,
                block: 0,
                enemies: &[("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(StickStrike),
                    Some(StickStrike),
                    Some(GuardRoll),
                ],
                tier: 3,
                streak: 1,
            },
        ),
        // 10: Stick Strike selected, ↑: B4 is empty, so a move.
        (
            Some(1),
            act(Arrow(Dir::Up), Perfect),
            Expect {
                player: "B4",
                hp: 30,
                block: 0,
                enemies: &[("B3", 6)],
                hand: [
                    Some(SnareRoll),
                    Some(StickStrike),
                    Some(StickStrike),
                    Some(GuardRoll),
                ],
                tier: 3,
                streak: 2,
            },
        ),
    ];

    for (i, (select, input, expect)) in steps.iter().enumerate() {
        let beat = i as u32 + 1;
        if let Some(slot) = select {
            c.select(*slot);
        }
        c.resolve_beat(*input);
        assert_eq!(c.outcome(), None, "beat {beat}: room ended early");
        check(beat, &c, expect);
    }

    // Beat 10 left Stick Strike selected.
    assert_eq!(c.selected(), Some(1));

    // 11: ↑, Perfect: 4 + 2 + 3 = 9 damage kills the Slime. Room cleared.
    c.resolve_beat(act(Arrow(Dir::Up), Perfect));
    assert!(c.enemies().is_empty());
    assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 30 }));
    assert_eq!(c.player().hp, 30);
    assert_eq!(c.groove().tier(), 3);
    assert_eq!(c.beat(), 11);
}
