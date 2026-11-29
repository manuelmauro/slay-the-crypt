//! The acceptance playthrough of room 1 (basement-encounters FR-004),
//! checked beat for beat against the combat core.

use crate::card::Card::{self, *};
use crate::combat::{Action, BeatInput, Combat, Grade, Outcome, Side};
use crate::content::{PLAYER_MAX_HP, room_1};
use crate::enemy::{EnemyId, Intent};

const BAT: EnemyId = EnemyId(0);
const SKELETON: EnemyId = EnemyId(1);
const SLIME: EnemyId = EnemyId(2);

/// One beat of the table: the target changes before it, its input, and the
/// state after it.
struct Beat {
    retarget: &'static [Side],
    input: BeatInput,
    hp: u32,
    block: u32,
    evade: bool,
    /// `(enemy, hp)` of each living enemy, left to right.
    enemies: &'static [(EnemyId, u32)],
    target: EnemyId,
    hand: [Option<Card>; 4],
    tier: u8,
    streak: u8,
}

fn play(slot: usize, grade: Grade) -> BeatInput {
    BeatInput::Act {
        action: Action::Slot(slot - 1),
        grade,
    }
}

fn check(beat: u32, c: &Combat, e: &Beat) {
    let p = c.player();
    assert_eq!(p.hp, e.hp, "beat {beat}: player hp");
    assert_eq!(p.block, e.block, "beat {beat}: block");
    assert_eq!(p.evade, e.evade, "beat {beat}: evade");
    let enemies: Vec<_> = c.enemies().iter().map(|en| (en.id, en.hp)).collect();
    assert_eq!(enemies, e.enemies, "beat {beat}: enemies");
    assert_eq!(c.target(), Some(e.target), "beat {beat}: target");
    assert_eq!(c.hand(), &e.hand, "beat {beat}: hand");
    assert_eq!(c.groove().tier(), e.tier, "beat {beat}: groove tier");
    assert_eq!(c.groove().streak(), e.streak, "beat {beat}: groove streak");
}

#[test]
fn room_1_acceptance_playthrough() {
    use Grade::*;
    use Side::*;

    let order = vec![
        KickDrum,
        DrumFill,
        GuardRoll,
        StickStrike,
        StickStrike,
        GuardRoll,
        StickStrike,
        SnareRoll,
        GuardRoll,
        StickStrike,
    ];
    let mut c = Combat::with_draw_order(&room_1(), order, PLAYER_MAX_HP);
    assert_eq!(c.target(), Some(BAT));
    let opening = c.telegraphs();
    assert_eq!(
        opening[1].intent,
        Some(Intent::Strike),
        "the Skeleton opens with a Strike"
    );
    assert!(opening[1].warning);

    let s = Some(StickStrike);
    let g = Some(GuardRoll);
    let beats = [
        // 1: → Skeleton. Kick Drum on the downbeat: 7 damage, staggered.
        Beat {
            retarget: &[Right],
            input: play(1, Good),
            hp: 30,
            block: 0,
            evade: false,
            enemies: &[(BAT, 4), (SKELETON, 1), (SLIME, 6)],
            target: SKELETON,
            hand: [s, Some(DrumFill), g, s],
            tier: 1,
            streak: 1,
        },
        // 2: Drum Fill. The delayed Strike is evaded.
        Beat {
            retarget: &[],
            input: play(2, Perfect),
            hp: 30,
            block: 0,
            evade: false,
            enemies: &[(BAT, 4), (SKELETON, 1), (SLIME, 6)],
            target: SKELETON,
            hand: [s, g, g, s],
            tier: 1,
            streak: 2,
        },
        // 3: Guard Roll, 6 block. The Bat swoops for 2.
        Beat {
            retarget: &[],
            input: play(2, Perfect),
            hp: 30,
            block: 4,
            evade: false,
            enemies: &[(BAT, 4), (SKELETON, 1), (SLIME, 6)],
            target: SKELETON,
            hand: [s, s, g, s],
            tier: 1,
            streak: 3,
        },
        // 4: → Slime. 4 + 5 kills it before its SPLAT. Block expires.
        Beat {
            retarget: &[Right],
            input: play(1, Good),
            hp: 30,
            block: 0,
            evade: false,
            enemies: &[(BAT, 4), (SKELETON, 1)],
            target: SKELETON,
            hand: [Some(SnareRoll), s, g, s],
            tier: 2,
            streak: 0,
        },
        // 5: The Skeleton dies.
        Beat {
            retarget: &[],
            input: play(2, Good),
            hp: 30,
            block: 0,
            evade: false,
            enemies: &[(BAT, 4)],
            target: BAT,
            hand: [Some(SnareRoll), g, g, s],
            tier: 2,
            streak: 1,
        },
        // 6: The Bat is airborne: Rest.
        Beat {
            retarget: &[],
            input: BeatInput::Act {
                action: Action::Space,
                grade: Perfect,
            },
            hp: 30,
            block: 0,
            evade: false,
            enemies: &[(BAT, 4)],
            target: BAT,
            hand: [Some(SnareRoll), g, g, s],
            tier: 2,
            streak: 2,
        },
        // 7: Guard Roll, 4 block. The Bat swoops for 2 and lands.
        Beat {
            retarget: &[],
            input: play(2, Good),
            hp: 30,
            block: 2,
            evade: false,
            enemies: &[(BAT, 4)],
            target: BAT,
            hand: [Some(SnareRoll), s, g, s],
            tier: 2,
            streak: 3,
        },
    ];

    for (i, b) in beats.iter().enumerate() {
        let beat = i as u32 + 1;
        for &side in b.retarget {
            c.retarget(side);
        }
        c.resolve_beat(b.input);
        check(beat, &c, b);
        assert_eq!(c.outcome(), None, "beat {beat}");
    }

    // 8: the Bat is on the ground. 6 damage: room cleared.
    assert!(!c.enemy(BAT).unwrap().airborne);
    c.resolve_beat(play(2, Perfect));
    assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    assert_eq!(c.player().hp, 30);
    assert_eq!(c.groove().tier(), 2);
    assert_eq!(
        c.groove().streak(),
        3,
        "beat 8 ends before Groove is settled"
    );
}
