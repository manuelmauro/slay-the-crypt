//! The acceptance playthrough of room 1 (basement-encounters FR-004),
//! checked beat for beat against the combat core.

use crate::card::Card::{self, *};
use crate::combat::{Combat, CombatEvent, Grade, Judgement, NoteState, Outcome};
use crate::content::{PLAYER_MAX_HP, room_1};
use crate::enemy::{EnemyId, Move};

const BAT: EnemyId = EnemyId(0);
const SKELETON: EnemyId = EnemyId(1);
const SLIME: EnemyId = EnemyId(2);
const PERFECT: Grade = Grade::Perfect;
const GOOD: Grade = Grade::Good;

/// Fires the card on key `key` (0 for D, up to 3 for K), checking which card it is.
fn press(c: &mut Combat, key: usize, card: Card, slot: u8, grade: Grade) -> Vec<CombatEvent> {
    assert_eq!(c.hand()[key], Some(card), "the card on that key");
    c.fire(key, slot, grade).expect("an open slot")
}

fn parry(c: &mut Combat, slot: u8, grade: Grade) -> Vec<CombatEvent> {
    let i = c.note_at(slot).expect("an enemy note");
    c.judge(i, Judgement::Hit(grade))
}

fn enemies(c: &Combat) -> Vec<(EnemyId, u32)> {
    c.enemies().iter().map(|e| (e.id, e.hp)).collect()
}

/// The enemy notes still on the timeline, in slot order.
fn timeline(c: &Combat) -> Vec<(u8, EnemyId, Move)> {
    let mut v: Vec<_> = c
        .notes()
        .iter()
        .filter(|n| n.is_on_timeline())
        .map(|n| (n.slot, n.enemy, n.by))
        .collect();
    v.sort_by_key(|n| n.0);
    v
}

fn open_slots(c: &Combat) -> Vec<u8> {
    (1..=8).filter(|&s| c.is_open(s)).collect()
}

#[test]
fn room_1_acceptance_playthrough() {
    let order = vec![
        KickDrum,
        StickStrike,
        GuardRoll,
        DrumFill,
        StickStrike,
        SnareRoll,
        StickStrike,
        GuardRoll,
    ];
    let mut c = Combat::with_draw_order(&room_1(), order, PLAYER_MAX_HP);

    // Round 1: the Bat's Swoops on 2 and 6, the Skeleton's Strikes on 4 and 8.
    assert_eq!(
        timeline(&c),
        [
            (2, BAT, Move::Swoop),
            (4, SKELETON, Move::Strike),
            (6, BAT, Move::Swoop),
            (8, SKELETON, Move::Strike),
        ]
    );
    assert_eq!(open_slots(&c), [1, 3, 5, 7]);

    // 1: D, Kick Drum. The Bat is airborne, so it hits the Skeleton: 7 and a
    // stagger. The Strike on 8 is pushed off; the one on 4 moves to 5.
    assert_eq!(c.target_at(1), Some(SKELETON));
    let events = press(&mut c, 0, KickDrum, 1, GOOD);
    assert!(events.contains(&CombatEvent::EnemyStaggered { enemy: SKELETON }));
    assert!(events.contains(&CombatEvent::NoteRemoved { enemy: SKELETON }));
    assert_eq!(enemies(&c), [(BAT, 6), (SKELETON, 7), (SLIME, 20)]);
    assert_eq!(open_slots(&c), [1, 3, 4, 7, 8]);
    // 2: the Swoop, parried Perfect: the counter deals 2.
    parry(&mut c, 2, PERFECT);
    assert_eq!(enemies(&c), [(BAT, 4), (SKELETON, 7), (SLIME, 20)]);
    // 3: F, Stick Strike. The Bat is on the ground: 4, it dies, and its
    // Swoop on 6 comes off.
    assert_eq!(c.target_at(3), Some(BAT));
    let events = press(&mut c, 1, StickStrike, 3, GOOD);
    assert!(events.contains(&CombatEvent::EnemyDied { enemy: BAT }));
    assert_eq!(open_slots(&c), [1, 3, 4, 6, 7, 8]);
    // 4: K, Drum Fill, Perfect: evade and +5.
    press(&mut c, 3, DrumFill, 4, PERFECT);
    assert!(c.player().evade);
    assert_eq!(c.fill_bonus(), Some(5));
    // 5: the Strike, parried Good: 2, prevented by the evade.
    parry(&mut c, 5, GOOD);
    assert_eq!(c.player().hp, 30);
    assert!(!c.player().evade);
    // 6: F, Stick Strike, Perfect: 4 + 2 + 5 = 11. The Skeleton dies.
    let events = press(&mut c, 1, StickStrike, 6, PERFECT);
    assert!(events.contains(&CombatEvent::EnemyDamaged {
        enemy: SKELETON,
        amount: 11
    }));
    assert_eq!(enemies(&c), [(SLIME, 20)]);
    // 7: F, Stick Strike: 4.
    press(&mut c, 1, StickStrike, 7, GOOD);
    assert_eq!(enemies(&c), [(SLIME, 16)]);
    // 8: D, Kick Drum, Perfect, off the downbeat: 3 + 2, and a finisher: + 3.
    let events = press(&mut c, 0, KickDrum, 8, PERFECT);
    assert!(events.contains(&CombatEvent::Finisher { card: KickDrum }));
    assert_eq!(enemies(&c), [(SLIME, 8)]);
    assert!(!c.has_pending_notes());

    c.finish_round();
    assert_eq!(c.groove().tier(), 2, "every judged slot was clean");
    assert_eq!(c.player().hp, 30);
    assert_eq!((c.draw_pile(), c.discard_pile()), (0, 4));

    // Round 2: SPLAT on 7.
    assert_eq!(timeline(&c), [(7, SLIME, Move::Splat)]);
    assert_eq!(c.notes()[0].state, NoteState::Pending);
    assert_eq!(open_slots(&c), [1, 2, 3, 4, 5, 6, 8]);
    // 1: D, Stick Strike: 4 + 1 for Groove ×2.
    press(&mut c, 0, StickStrike, 1, GOOD);
    assert_eq!(enemies(&c), [(SLIME, 3)]);
    // 2: F, Snare Roll, Perfect: 2 + 1 + 1. The Slime dies: room cleared.
    let events = press(&mut c, 1, SnareRoll, 2, PERFECT);
    assert_eq!(events.last(), Some(&CombatEvent::RoomCleared { gold: 20 }));
    assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    assert_eq!(c.player().hp, 30);
    assert_eq!(c.groove().tier(), 2);
}
