//! The acceptance playthrough of room 1 (basement-encounters FR-004),
//! checked note for note against the combat core.

use crate::card::Card::{self, *};
use crate::combat::{
    Combat, CombatEvent, Grade, Judgement, NoteState, Outcome, Owner, Phase, Side,
};
use crate::content::{PLAYER_MAX_HP, room_1};
use crate::enemy::{EnemyId, Move};

const BAT: EnemyId = EnemyId(0);
const SKELETON: EnemyId = EnemyId(1);
const SLIME: EnemyId = EnemyId(2);
const PERFECT: Judgement = Judgement::Hit(Grade::Perfect);
const GOOD: Judgement = Judgement::Hit(Grade::Good);

fn put(c: &mut Combat, card: Card, start: u8) -> usize {
    let i = c
        .hand()
        .iter()
        .position(|&h| h == Some(card))
        .expect("in hand");
    c.place(i, start).expect("a valid placement")
}

/// Judges the next note in time order, checking its slot.
fn play(c: &mut Combat, slot: u8, judgement: Judgement) -> Vec<CombatEvent> {
    let i = (0..c.notes().len())
        .filter(|&i| c.notes()[i].state == NoteState::Pending)
        .min_by_key(|&i| c.notes()[i].slot)
        .expect("a note to play");
    assert_eq!(c.notes()[i].slot, slot, "the next note");
    c.judge(i, judgement)
}

fn enemies(c: &Combat) -> Vec<(EnemyId, u32)> {
    c.enemies().iter().map(|e| (e.id, e.hp)).collect()
}

#[test]
fn room_1_acceptance_playthrough() {
    let order = vec![
        KickDrum,
        StickStrike,
        StickStrike,
        GuardRoll,
        DrumFill,
        StickStrike,
        StickStrike,
        GuardRoll,
        SnareRoll,
        GuardRoll,
    ];
    let mut c = Combat::with_draw_order(&room_1(), order, PLAYER_MAX_HP);

    // Turn 1: the Bat's Swoop on slot 3, the Skeleton's Strike on slot 5.
    let staff: Vec<_> = c.notes().iter().map(|n| (n.slot, n.owner)).collect();
    assert_eq!(
        staff,
        [
            (3, Owner::Enemy(BAT, Move::Swoop)),
            (5, Owner::Enemy(SKELETON, Move::Strike))
        ]
    );
    assert_eq!(
        c.cards_in_hand(),
        [KickDrum, StickStrike, StickStrike, GuardRoll, DrumFill]
    );
    let kick = put(&mut c, KickDrum, 1);
    c.retarget(kick, Side::Right);
    put(&mut c, StickStrike, 4);
    let last = put(&mut c, StickStrike, 7);
    c.retarget(last, Side::Right);
    // Placed cards leave their places empty; the others keep theirs.
    assert_eq!(
        c.hand(),
        &[None, None, None, Some(GuardRoll), Some(DrumFill)]
    );
    c.perform();

    // 1: Kick Drum on the downbeat. The Strike moves to slot 7 and is removed.
    let events = play(&mut c, 1, GOOD);
    assert!(events.contains(&CombatEvent::EnemyStaggered { enemy: SKELETON }));
    assert!(events.contains(&CombatEvent::NoteRemoved { enemy: SKELETON }));
    assert_eq!(enemies(&c), [(BAT, 4), (SKELETON, 1), (SLIME, 6)]);
    // 3: the Swoop, parried Perfect: the counter deals 2.
    play(&mut c, 3, PERFECT);
    assert_eq!(enemies(&c), [(BAT, 2), (SKELETON, 1), (SLIME, 6)]);
    assert_eq!(c.player().hp, 30);
    // 4: right after the Swoop the Bat is on the ground. 4 damage: it dies.
    play(&mut c, 4, GOOD);
    assert_eq!(enemies(&c), [(SKELETON, 1), (SLIME, 6)]);
    // 7: the last card, every note clean: a finisher, 6 + 3. The Skeleton dies.
    let events = play(&mut c, 7, PERFECT);
    assert!(events.contains(&CombatEvent::Finisher { card: StickStrike }));
    assert_eq!(enemies(&c), [(SLIME, 6)]);
    assert!(!c.has_pending_notes());

    c.finish_turn();
    assert_eq!(c.groove().tier(), 2, "every note was clean");
    assert_eq!(c.player().hp, 30);
    assert_eq!((c.draw_pile(), c.discard_pile()), (0, 5));

    // Turn 2: SPLAT on slot 7.
    assert_eq!(c.phase(), Phase::Composing);
    assert_eq!(
        c.cards_in_hand(),
        [StickStrike, StickStrike, GuardRoll, SnareRoll, GuardRoll]
    );
    let staff: Vec<_> = c.notes().iter().map(|n| (n.slot, n.owner)).collect();
    assert_eq!(staff, [(7, Owner::Enemy(SLIME, Move::Splat))]);
    put(&mut c, StickStrike, 1);
    put(&mut c, StickStrike, 2);
    c.perform();

    // 1: 4 + 1 for Groove ×2.
    play(&mut c, 1, GOOD);
    assert_eq!(enemies(&c), [(SLIME, 1)]);
    // 2: a finisher, 4 + 2 + 1 + 3. The Slime dies: room cleared.
    let events = play(&mut c, 2, PERFECT);
    assert!(events.contains(&CombatEvent::Finisher { card: StickStrike }));
    assert_eq!(events.last(), Some(&CombatEvent::RoomCleared { gold: 20 }));
    assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    assert_eq!(c.player().hp, 30);
    assert_eq!(c.groove().tier(), 2);
}
