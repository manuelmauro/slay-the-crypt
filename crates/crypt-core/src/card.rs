//! Cards (drummer-starter-deck FR-001).

/// Every card in the demo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Card {
    StickStrike,
    GuardRoll,
    KickDrum,
    SnareRoll,
    DrumFill,
}

/// How a card is played (combat FR-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    /// Played with an arrow at an adjacent enemy (reach 1).
    Attack,
    /// Played with Space.
    Skill,
    /// Played with an arrow, in that direction.
    Move,
    /// Played with an arrow held over three beats (combat FR-014).
    Charge,
}

// drummer-starter-deck FR-001: the numbers on each card.
pub const STRIKE_DAMAGE: u32 = 4;
pub const STRIKE_PERFECT: u32 = 2;
pub const GUARD_BLOCK: u32 = 4;
pub const GUARD_PERFECT: u32 = 2;
pub const KICK_DOWNBEAT_DAMAGE: u32 = 7;
pub const KICK_OFFBEAT_DAMAGE: u32 = 3;
pub const KICK_PERFECT: u32 = 2;
pub const SNARE_DAMAGE: u32 = 5;
pub const SNARE_PERFECT: u32 = 2;
pub const FILL_DASH: u8 = 2;
pub const FILL_BONUS: u32 = 3;
pub const FILL_BONUS_PERFECT: u32 = 5;

impl Card {
    pub const fn kind(self) -> CardKind {
        match self {
            Card::StickStrike | Card::KickDrum => CardKind::Attack,
            Card::GuardRoll => CardKind::Skill,
            Card::DrumFill => CardKind::Move,
            Card::SnareRoll => CardKind::Charge,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Card::StickStrike => "Stick Strike",
            Card::GuardRoll => "Guard Roll",
            Card::KickDrum => "Kick Drum",
            Card::SnareRoll => "Snare Roll",
            Card::DrumFill => "Drum Fill",
        }
    }

    /// One short line of card text (demo FR-010, drummer-starter-deck FR-005).
    pub const fn text(self) -> &'static str {
        match self {
            Card::StickStrike => "4 dmg. Perfect +2",
            Card::GuardRoll => "4 block. Perfect +2",
            Card::KickDrum => "Downbeat: 7 + push. Else 3",
            Card::SnareRoll => "Hold 2 beats: 5 to 3 tiles",
            Card::DrumFill => "Dash 2. Next attack +3",
        }
    }
}

/// The ten-card starter deck, in deck-list order (drummer-starter-deck FR-001).
pub fn starter_deck() -> Vec<Card> {
    let mut deck = Vec::with_capacity(10);
    deck.extend([Card::StickStrike; 4]);
    deck.extend([Card::GuardRoll; 3]);
    deck.extend([Card::KickDrum, Card::SnareRoll, Card::DrumFill]);
    deck
}

#[cfg(test)]
mod tests {
    use super::Card::*;
    use super::*;

    #[test]
    fn the_starter_deck_has_the_listed_copies() {
        let deck = starter_deck();
        let count = |c| deck.iter().filter(|&&d| d == c).count();
        assert_eq!(deck.len(), 10);
        assert_eq!(count(Card::StickStrike), 4);
        assert_eq!(count(Card::GuardRoll), 3);
        assert_eq!(count(Card::KickDrum), 1);
        assert_eq!(count(Card::SnareRoll), 1);
        assert_eq!(count(Card::DrumFill), 1);
    }

    #[test]
    fn kinds_match_the_deck_table() {
        assert_eq!(Card::StickStrike.kind(), CardKind::Attack);
        assert_eq!(Card::KickDrum.kind(), CardKind::Attack);
        assert_eq!(Card::GuardRoll.kind(), CardKind::Skill);
        assert_eq!(Card::SnareRoll.kind(), CardKind::Charge);
        assert_eq!(Card::DrumFill.kind(), CardKind::Move);
    }

    #[test]
    fn card_text_is_one_short_line() {
        for card in starter_deck() {
            assert!(!card.text().contains('\n'));
            assert!(card.text().len() <= 28, "{}", card.name());
        }
    }

    #[test]
    fn names_match_the_deck_table() {
        let names: Vec<_> = [StickStrike, GuardRoll, KickDrum, SnareRoll, DrumFill]
            .map(Card::name)
            .into();
        assert_eq!(
            names,
            [
                "Stick Strike",
                "Guard Roll",
                "Kick Drum",
                "Snare Roll",
                "Drum Fill"
            ]
        );
        for card in starter_deck() {
            assert!(!card.text().is_empty());
        }
    }

    #[test]
    fn card_text_states_the_numbers_in_the_deck_table() {
        assert_eq!(StickStrike.text(), "4 dmg. Perfect +2");
        assert_eq!(GuardRoll.text(), "4 block. Perfect +2");
        assert_eq!(KickDrum.text(), "Downbeat: 7 + push. Else 3");
        assert_eq!(SnareRoll.text(), "Hold 2 beats: 5 to 3 tiles");
        assert_eq!(DrumFill.text(), "Dash 2. Next attack +3");
    }
}
