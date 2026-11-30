//! The words for what is on the staff: the inspector's description of the
//! slot under the cursor, and each enemy move's line on its panel
//! (onboarding FR-008, FR-009).

use crate::combat::SLOTS;
use crate::combat::{COUNTER_DAMAGE, Combat, NoteState, Owner};
use crate::enemy::{ANSWER_DAMAGE, ANSWER_OFFSET, Move};
use crate::guide::{count, counts, wrap};

/// The widest an inspector line may be, in characters (onboarding FR-009).
pub const INSPECT_WIDTH: usize = 29;
/// The widest an enemy panel line may be, in characters (onboarding FR-008).
pub const PANEL_WIDTH: usize = 22;

/// A move's line on its enemy's panel: the move, its damage, its counts and
/// how to answer it, on a second line when one is too narrow.
pub fn move_line(m: Move, slots: &[u8]) -> Vec<String> {
    let what = format!("{} {} on {}", m.name(), m.damage(), counts(slots));
    let answer = if m.parryable() { "parry F" } else { "block it" };
    if what.len() + 2 + answer.len() <= PANEL_WIDTH {
        vec![format!("{what}, {answer}")]
    } else {
        vec![what, format!("  {answer}")]
    }
}

/// What the inspector says about `slot` (onboarding FR-009).
pub fn describe(combat: &Combat, slot: u8) -> Vec<String> {
    let mut lines = vec![format!("CURSOR ON {}", count(slot))];
    let mut say = |text: &str| lines.extend(wrap(text, INSPECT_WIDTH));
    let note = combat
        .notes()
        .iter()
        .find(|n| n.slot == slot && n.state != NoteState::Removed);
    if let Some(n) = note
        && let Owner::Enemy(id, m) = n.owner
        && let Some(e) = combat.enemy(id)
    {
        let damage = m.damage();
        say(&format!(
            "{}: {}, {damage} damage.",
            e.kind.name(),
            m.name()
        ));
        if m.parryable() {
            let bonus = combat.counter_bonus().unwrap_or(0);
            say("Press F on it to parry:");
            say(&format!(
                "- Perfect: no damage, deal {}",
                COUNTER_DAMAGE + bonus
            ));
            say(&if bonus > 0 {
                format!("- Good: take {}, deal {bonus}", damage / 2)
            } else {
                format!("- Good: take {} (half)", damage / 2)
            });
            say(&format!("- Miss: take {damage}"));
        } else {
            say("It can't be parried: F does nothing, and it always lands.");
        }
        match m {
            Move::Swoop => {
                if let Some(open) = combat.bat_opening(id) {
                    say(&format!(
                        "Then the Bat lands: attacks hit it on {}.",
                        counts(&open)
                    ));
                }
            }
            Move::Strike => say("A Kick Drum on 1 staggers it."),
            Move::Echo => say("It moves to follow your first note."),
            Move::Call => say(&format!(
                "Part of its call: answer it on {}.",
                counts(&e.answer_slots())
            )),
            Move::Splat => {}
        }
        say("Block and evade soak what gets through.");
        return lines;
    }
    if let Some(i) = combat.placement_at(slot) {
        let p = combat.placements()[i];
        let is_note = p.note_slots().any(|s| s == slot);
        let what = if is_note { "a note" } else { "a rest" };
        say(&format!("Your {}: {what}.", p.card.name()));
        say(p.card.text());
        if let Some(e) = p.target.and_then(|id| combat.enemy(id)) {
            say(&format!("Aimed at {}. Up/Down to change.", e.kind.name()));
        }
        say(if is_note {
            "Press J on it in time."
        } else {
            "Play nothing here."
        });
        return lines;
    }
    let opening = combat
        .enemies()
        .iter()
        .any(|e| combat.bat_opening(e.id).is_some_and(|o| o.contains(&slot)));
    if opening {
        say(
            "The Bat's opening: it is on the ground here, so an attack whose last note is here hits it.",
        );
        return lines;
    }
    let boss = combat
        .enemies()
        .iter()
        .find(|e| e.answer_slots().contains(&slot));
    if let Some(e) = boss {
        say(&format!(
            "Answer slot. Play a note on each of {}, and none elsewhere on {} to {}, to deal the {} {ANSWER_DAMAGE}. If not, its solo deals you {}.",
            counts(&e.answer_slots()),
            count(ANSWER_OFFSET + 1),
            count(SLOTS),
            e.kind.name(),
            e.solo_damage()
        ));
        return lines;
    }
    say("Empty. Press 1-5 to place a card starting here.");
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card::{self, *};
    use crate::combat::{Grade, Judgement};
    use crate::content::{Room, boss_room, room_1, room_2, room_3, run_rooms};

    fn fight(room: &Room, order: &[Card]) -> Combat {
        Combat::with_draw_order(room, order.to_vec(), 30)
    }

    fn put(c: &mut Combat, card: Card, start: u8) {
        let i = c
            .hand()
            .iter()
            .position(|&h| h == Some(card))
            .expect("in hand");
        c.place(i, start).expect("a valid placement");
    }

    #[test]
    fn a_parryable_note_spells_out_each_judgement() {
        let c = fight(&room_1(), &[]);
        assert_eq!(
            describe(&c, 5),
            [
                "CURSOR ON 3",
                "Skeleton: Strike, 5 damage.",
                "Press F on it to parry:",
                "- Perfect: no damage, deal 2",
                "- Good: take 2 (half)",
                "- Miss: take 5",
                "A Kick Drum on 1 staggers it.",
                "Block and evade soak what",
                "gets through.",
            ]
        );
    }

    #[test]
    fn a_note_that_cannot_be_parried_says_so() {
        let c = fight(&room_3(), &[]);
        assert_eq!(
            describe(&c, 7),
            [
                "CURSOR ON 4",
                "Green Slime: SPLAT, 4 damage.",
                "It can't be parried: F does",
                "nothing, and it always lands.",
                "Block and evade soak what",
                "gets through.",
            ]
        );
    }

    #[test]
    fn a_swoop_points_at_the_bats_opening() {
        let c = fight(&room_1(), &[]);
        let text = describe(&c, 3).join(" ");
        assert!(text.contains("Bat: Swoop, 2 damage."), "{text}");
        assert!(text.contains("- Good: take 1 (half)"), "{text}");
        assert!(
            text.contains("Then the Bat lands: attacks hit it on 2& 3."),
            "{text}"
        );
    }

    #[test]
    fn an_echo_and_a_call_say_what_is_particular_to_them() {
        let c = fight(&room_2(), &[]);
        let echo = c
            .notes()
            .iter()
            .find(|n| matches!(n.owner, Owner::Enemy(_, Move::Echo)))
            .unwrap()
            .slot;
        assert!(
            describe(&c, echo)
                .join(" ")
                .contains("It moves to follow your first note.")
        );
        let c = fight(&boss_room(), &[]);
        let text = describe(&c, 1).join(" ");
        assert!(text.contains("Bone Drummer: Call, 2 damage."), "{text}");
        assert!(
            text.contains("Part of its call: answer it on 3 4."),
            "{text}"
        );
    }

    #[test]
    fn a_counter_bonus_adds_to_both_parries() {
        let mut c = fight(&room_1(), &[Sidestick]);
        put(&mut c, Sidestick, 1);
        c.perform();
        let first = c.notes().iter().position(|n| n.slot == 1).unwrap();
        c.judge(first, Judgement::Hit(Grade::Perfect));
        let lines = describe(&c, 5);
        assert!(
            lines.contains(&"- Perfect: no damage, deal 7".to_string()),
            "{lines:?}"
        );
        assert!(
            lines.contains(&"- Good: take 2, deal 5".to_string()),
            "{lines:?}"
        );
    }

    #[test]
    fn the_players_notes_and_rests_name_their_card() {
        let mut c = fight(&room_1(), &[GuardRoll, StickStrike]);
        put(&mut c, GuardRoll, 1);
        put(&mut c, StickStrike, 4);
        assert_eq!(
            describe(&c, 1),
            [
                "CURSOR ON 1",
                "Your Guard Roll: a note.",
                "4 block. Perfect +2",
                "Press J on it in time.",
            ]
        );
        assert_eq!(describe(&c, 2)[1], "Your Guard Roll: a rest.");
        assert_eq!(describe(&c, 2)[3], "Play nothing here.");
        assert_eq!(
            describe(&c, 4)[3..5],
            ["Aimed at Bat. Up/Down to", "change."]
        );
    }

    #[test]
    fn an_opening_an_answer_slot_and_an_empty_slot_are_explained() {
        let c = fight(&room_1(), &[]);
        assert_eq!(
            describe(&c, 4),
            [
                "CURSOR ON 2&",
                "The Bat's opening: it is on",
                "the ground here, so an attack",
                "whose last note is here hits",
                "it.",
            ]
        );
        assert_eq!(
            describe(&c, 8),
            [
                "CURSOR ON 4&",
                "Empty. Press 1-5 to place a",
                "card starting here."
            ]
        );
        let c = fight(&boss_room(), &[]);
        let text = describe(&c, 5).join(" ");
        assert!(
            text.contains(
                "Answer slot. Play a note on each of 3 4, and none elsewhere on 3 to 4&, \
                 to deal the Bone Drummer 8. If not, its solo deals you 6."
            ),
            "{text}"
        );
    }

    #[test]
    fn a_dead_enemys_slot_reads_as_empty() {
        let mut c = fight(&room_1(), &[StickStrike]);
        put(&mut c, StickStrike, 4);
        c.perform();
        let swoop = c.notes().iter().position(|n| n.slot == 3).unwrap();
        c.judge(swoop, Judgement::Hit(Grade::Perfect));
        // The counter takes the Bat to 2 HP; the Strike on its opening kills it.
        let strike = c.notes().iter().position(|n| n.slot == 4).unwrap();
        c.judge(strike, Judgement::Hit(Grade::Perfect));
        assert!(c.enemy(crate::enemy::EnemyId(0)).is_none());
        assert_eq!(describe(&c, 3)[1], "Empty. Press 1-5 to place a");
    }

    #[test]
    fn every_line_fits_the_side_panel() {
        for room in run_rooms() {
            let c = fight(&room, &[]);
            for slot in 1..=SLOTS {
                for line in describe(&c, slot) {
                    assert!(line.len() <= INSPECT_WIDTH, "too wide: {line}");
                }
            }
        }
    }

    #[test]
    fn a_move_line_says_how_to_answer_it() {
        assert_eq!(move_line(Move::Strike, &[5]), ["Strike 5 on 3, parry F"]);
        assert_eq!(move_line(Move::Splat, &[7]), ["SPLAT 4 on 4, block it"]);
        assert_eq!(
            move_line(Move::Call, &[1, 2, 4]),
            ["Call 2 on 1 1& 2&", "  parry F"]
        );
        for m in [
            Move::Swoop,
            Move::Strike,
            Move::Splat,
            Move::Echo,
            Move::Call,
        ] {
            for line in move_line(m, &[1, 2, 3, 4]) {
                assert!(line.len() <= PANEL_WIDTH, "too wide: {line}");
            }
        }
    }
}
