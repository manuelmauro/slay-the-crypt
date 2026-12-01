//! The How to Play guide and the words the telegraphs use (onboarding).

use crate::card::Card;
use crate::combat::{COUNTER_DAMAGE, FINISHER_BONUS, HAND_SIZE, SLOTS};
use crate::content::{PLAYER_MAX_HP, TEMPO_STEP, run_rooms};
use crate::enemy::{
    ANSWER_DAMAGE, ANSWER_OFFSET, BAT_DAMAGE, BAT_HP, CALL_DAMAGE, DRUMMER_HP, ECHO_DAMAGE,
    EnemyKind, Move, SKELETON_DAMAGE, SKELETON_HP, SLIME_HP, SOLO_DAMAGE, SPLAT_DAMAGE, SPLAT_SLOT,
    WISP_HP,
};
use crate::groove::MAX_TIER;
use crate::timing::{PERFECT, WINDOW};

/// The widest a guide line may be, in characters (onboarding FR-006).
pub const GUIDE_WIDTH: usize = 76;
/// The most lines a guide page may have (onboarding FR-006).
pub const GUIDE_LINES: usize = 18;

/// A slot's name on screen: its count, one beat each, 1 to 8 (onboarding
/// FR-007).
pub fn count(slot: u8) -> String {
    slot.to_string()
}

/// Several slots' counts, separated by spaces.
pub fn counts(slots: &[u8]) -> String {
    slots
        .iter()
        .map(|&s| count(s))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Breaks `text` into lines of at most `width` characters, between words.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// A staff cell drawn as an example (onboarding FR-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Example {
    /// One of the player's notes, of this card.
    Note(Card),
    /// A rest inside this card.
    Rest(Card),
    /// An enemy's note.
    Enemy(EnemyKind, Move),
    Empty,
}

/// A page of the guide (onboarding FR-004).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub title: &'static str,
    /// Wrapped lines; an empty one separates paragraphs.
    pub lines: Vec<String>,
    /// Example cells drawn under the text, left to right.
    pub examples: Vec<Example>,
}

fn page(title: &'static str, paragraphs: &[String], examples: Vec<Example>) -> Page {
    let mut lines = Vec::new();
    for (i, p) in paragraphs.iter().enumerate() {
        if i > 0 {
            lines.push(String::new());
        }
        lines.extend(wrap(p, GUIDE_WIDTH));
    }
    Page {
        title,
        lines,
        examples,
    }
}

fn ms(seconds: f64) -> u32 {
    (seconds * 1000.0).round() as u32
}

/// The guide's pages, in order (onboarding FR-004, FR-005).
pub fn pages() -> Vec<Page> {
    let rooms = run_rooms().len();
    let answer_first = count(1 + ANSWER_OFFSET);
    let answer_last = count(SLOTS);
    let call_last = count(ANSWER_OFFSET);
    vec![
        page(
            "THE IDEA",
            &[
                format!(
                    "Each turn is two measures of music: {SLOTS} slots, one per beat, counted 1 to {SLOTS}."
                ),
                "First the enemies write their attacks on the staff. Then you COMPOSE: \
                 place cards from your hand in the free slots around them. Then you \
                 PERFORM: the staff plays, and you play your notes in time with the music."
                    .into(),
                "How well you play decides what your cards do. Defeat every enemy to \
                 clear the room. At 0 HP the run is over."
                    .into(),
                "Below, a staff: a Kick Drum and its rest, a Skeleton's Strike, a Stick \
                 Strike, a Guard Roll and its rest, and a Slime's SPLAT."
                    .into(),
            ],
            vec![
                Example::Note(Card::KickDrum),
                Example::Rest(Card::KickDrum),
                Example::Enemy(EnemyKind::Skeleton, Move::Strike),
                Example::Note(Card::StickStrike),
                Example::Note(Card::GuardRoll),
                Example::Rest(Card::GuardRoll),
                Example::Enemy(EnemyKind::GreenSlime, Move::Splat),
                Example::Empty,
            ],
        ),
        page(
            "COMPOSING",
            &[
                format!(
                    "Your hand holds {HAND_SIZE} cards, keyed 1 to {HAND_SIZE}. Each shows \
                     its pattern: x is a note you will play, . is a rest."
                ),
                "Move the cursor with Left and Right, and press a card's key to place it \
                 starting there. Backspace on a placed card takes it back."
                    .into(),
                "A card's notes can't land on an enemy note or on another card. Some \
                 cards must start on an odd beat (1 3 5 7), others on an even beat (2 4 6 8)."
                    .into(),
                "Attacks hit the enemy named on the staff. Up and Down change it.".into(),
                "Space plays the staff so you can hear it first. Enter starts the \
                 performance. Nothing is timed while you compose."
                    .into(),
                "On a gamepad: LB and RB pick a card, A places it, B takes it back, the \
                 D-pad moves and aims, X plays the staff and Y starts."
                    .into(),
            ],
            Vec::new(),
        ),
        page(
            "PERFORMING",
            &[
                "After a count-in of four beats, a line sweeps across the staff. Hit each \
                 of your notes as the line crosses it, with the key of its card's colour. \
                 Each note's cell fills up during the beat before it."
                    .into(),
                "Your deck starts with two colours: J for red attacks, F for blue skills. \
                 Reward cards add K for yellow attacks and D for green skills. On a \
                 gamepad they are B, X, Y and A."
                    .into(),
                format!(
                    "Within {} ms of the note is PERFECT, within {} ms is GOOD, and anything \
                     further off is a MISS.",
                    ms(PERFECT),
                    ms(WINDOW)
                ),
                "A card works only if all its notes are hit, and its Perfect bonus needs \
                 them all Perfect. A MISS fails that card alone: your other cards still work."
                    .into(),
                "Careful: a colour pressed away from your notes, or the wrong colour on one, \
                 counts as a MISS on the nearest. Parry does the same with enemy notes."
                    .into(),
                "If hits feel early or late, use Calibrate on the title screen.".into(),
            ],
            Vec::new(),
        ),
        page(
            "ENEMY NOTES",
            &[
                "Bright red cells are enemy attacks, with the enemy, the move and its \
                 damage. Press Space (a shoulder button or trigger on a gamepad) on them as the line \
                 crosses, to parry:"
                    .into(),
                format!("- Perfect parry: you take nothing, and deal {COUNTER_DAMAGE} back."),
                "- Good parry: you take half the damage, rounded down.".into(),
                "- Miss: you take all of it.".into(),
                "Purple cells can't be parried: parrying does nothing on them. Only block \
                 and evade help."
                    .into(),
                "Block soaks up damage before your HP, and lasts until the end of the \
                 turn. Evade dodges the next hit completely."
                    .into(),
                "While composing, move the cursor onto any slot and the panel on the right \
                 says exactly what it does."
                    .into(),
            ],
            vec![
                Example::Enemy(EnemyKind::Skeleton, Move::Strike),
                Example::Enemy(EnemyKind::GreenSlime, Move::Splat),
                Example::Note(Card::StickStrike),
            ],
        ),
        page(
            "GROOVE AND THE RUN",
            &[
                format!(
                    "Groove starts each room at x1. A clean turn, with no Miss, raises it \
                     by one, up to x{MAX_TIER}. A Miss lowers it by one, and losing any HP \
                     drops it to x1. Each tier above x1 adds 1 damage to every attack."
                ),
                format!(
                    "If the turn is still clean when your last card resolves, that card \
                     is a FINISHER: +{FINISHER_BONUS} damage, or +{FINISHER_BONUS} block."
                ),
                "The gold for a cleared room is multiplied by your Groove.".into(),
                format!(
                    "The run is {} rooms and then the boss, each {TEMPO_STEP} BPM faster \
                     than the last. Your {PLAYER_MAX_HP} HP carry over from room to room. \
                     After each room before the boss, take one of three cards into your \
                     deck, or skip.",
                    rooms - 1
                ),
            ],
            Vec::new(),
        ),
        page(
            "THE BASEMENT",
            &[
                format!(
                    "Bat, {BAT_HP} HP. Swoop: {BAT_DAMAGE} damage. It is airborne, so attacks \
                     miss it, except on the two slots after its Swoop, marked opening."
                ),
                format!(
                    "Skeleton, {SKELETON_HP} HP. Strike: {SKELETON_DAMAGE} damage. A Kick \
                     Drum on 1 staggers it, pushing its Strike two beats later."
                ),
                format!(
                    "Green Slime, {SLIME_HP} HP. It winds up for a turn, then SPLATs for \
                     {SPLAT_DAMAGE} on {}. SPLAT can't be parried: block it.",
                    count(SPLAT_SLOT)
                ),
                format!(
                    "Echo Wisp, {WISP_HP} HP. Echo: {ECHO_DAMAGE} damage, on the first free \
                     slot after your first note. Where you start decides where it hits."
                ),
                format!(
                    "Bone Drummer, the boss, {DRUMMER_HP} HP. It calls on 1 to {call_last} \
                     ({CALL_DAMAGE} damage a note, parry them). Play the same rhythm back on \
                     {answer_first} to {answer_last}, and nothing else there, to deal it \
                     {ANSWER_DAMAGE}. If not, its drum solo deals you {}, or {} once it is \
                     down to {} HP.",
                    SOLO_DAMAGE[0],
                    SOLO_DAMAGE[1],
                    DRUMMER_HP / 2
                ),
            ],
            Vec::new(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_named_by_their_count() {
        let names: Vec<String> = (1..=SLOTS).map(count).collect();
        assert_eq!(names, ["1", "2", "3", "4", "5", "6", "7", "8"]);
        assert_eq!(counts(&[5, 6, 8]), "5 6 8");
    }

    #[test]
    fn wrapping_breaks_between_words_within_the_width() {
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
        assert_eq!(wrap("one two", 7), ["one two"]);
        assert_eq!(wrap("  spaced   out  ", 20), ["spaced out"]);
        assert!(wrap("", 5).is_empty());
    }

    #[test]
    fn a_word_longer_than_the_width_gets_a_line_of_its_own() {
        assert_eq!(wrap("a enormous b", 4), ["a", "enormous", "b"]);
    }

    #[test]
    fn the_guide_has_six_pages_that_fit_the_window() {
        let pages = pages();
        let titles: Vec<&str> = pages.iter().map(|p| p.title).collect();
        assert_eq!(
            titles,
            [
                "THE IDEA",
                "COMPOSING",
                "PERFORMING",
                "ENEMY NOTES",
                "GROOVE AND THE RUN",
                "THE BASEMENT"
            ]
        );
        for p in &pages {
            assert!(p.lines.len() <= GUIDE_LINES, "{} is too long", p.title);
            for line in &p.lines {
                assert!(line.len() <= GUIDE_WIDTH, "too wide: {line}");
            }
        }
    }

    #[test]
    fn paragraphs_are_separated_by_an_empty_line() {
        let p = page("T", &["a b".into(), "c".into()], Vec::new());
        assert_eq!(p.lines, ["a b", "", "c"]);
    }

    #[test]
    fn the_guide_quotes_the_rules_numbers() {
        let text: String = pages()
            .iter()
            .flat_map(|p| p.lines.clone())
            .collect::<Vec<_>>()
            .join(" ");
        for expected in [
            "Within 40 ms of the note is PERFECT, within 100 ms is GOOD",
            "deal 2 back",
            "up to x4",
            "FINISHER: +3 damage, or +3 block",
            "The run is 3 rooms and then the boss, each 10 BPM faster",
            "J for red attacks, F for blue skills",
            "K for yellow attacks and D for green skills",
            "Bat, 4 HP. Swoop: 2 damage",
            "Skeleton, 8 HP. Strike: 5 damage",
            "SPLATs for 4 on 7.",
            "Echo Wisp, 7 HP. Echo: 3 damage",
            "Bone Drummer, the boss, 40 HP. It calls on 1 to 4 (2 damage",
            "back on 5 to 8",
            "to deal it 8. If not, its drum solo deals you 6, or 9 once it is down to 20 HP.",
            "keyed 1 to 5",
        ] {
            assert!(text.contains(expected), "missing: {expected}\n{text}");
        }
    }

    #[test]
    fn the_first_and_fourth_pages_draw_examples() {
        let pages = pages();
        assert_eq!(pages[0].examples.len(), usize::from(SLOTS));
        assert_eq!(
            pages[3].examples,
            [
                Example::Enemy(EnemyKind::Skeleton, Move::Strike),
                Example::Enemy(EnemyKind::GreenSlime, Move::Splat),
                Example::Note(Card::StickStrike),
            ]
        );
        assert!(
            pages
                .iter()
                .enumerate()
                .all(|(i, p)| i == 0 || i == 3 || p.examples.is_empty())
        );
    }
}
