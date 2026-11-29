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

/// What a card acts on (combat FR-010).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    /// Deals damage; aimed at a target unless it hits every enemy.
    Attack,
    /// Acts on the player.
    Skill,
}

// drummer-starter-deck FR-001: the numbers on each card.
pub const STRIKE_DAMAGE: u32 = 4;
pub const STRIKE_PERFECT: u32 = 2;
pub const GUARD_BLOCK: u32 = 4;
pub const GUARD_PERFECT: u32 = 2;
pub const KICK_DOWNBEAT_DAMAGE: u32 = 7;
pub const KICK_OFFBEAT_DAMAGE: u32 = 3;
pub const KICK_PERFECT: u32 = 2;
pub const SNARE_DAMAGE: u32 = 2;
pub const SNARE_PERFECT: u32 = 1;
pub const FILL_BONUS: u32 = 3;
pub const FILL_BONUS_PERFECT: u32 = 5;

impl Card {
    pub const fn kind(self) -> CardKind {
        match self {
            Card::StickStrike | Card::KickDrum | Card::SnareRoll => CardKind::Attack,
            Card::GuardRoll | Card::DrumFill => CardKind::Skill,
        }
    }

    /// Whether it is aimed at one enemy (combat FR-010).
    pub const fn has_target(self) -> bool {
        matches!(self, Card::StickStrike | Card::KickDrum)
    }

    /// Whether it deals more on a downbeat: slot 1 or 5
    /// (drummer-starter-deck FR-002).
    pub const fn wants_a_downbeat(self) -> bool {
        matches!(self, Card::KickDrum)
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
            Card::KickDrum => "On 1 or 5: 7+stagger, else 3",
            Card::SnareRoll => "2 dmg to every enemy",
            Card::DrumFill => "Evade. Next attack +3",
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

    const ALL: [Card; 5] = [StickStrike, GuardRoll, KickDrum, SnareRoll, DrumFill];

    #[test]
    fn the_starter_deck_has_the_listed_copies() {
        let deck = starter_deck();
        let count = |c| deck.iter().filter(|&&d| d == c).count();
        assert_eq!(deck.len(), 10);
        assert_eq!(count(StickStrike), 4);
        assert_eq!(count(GuardRoll), 3);
        assert_eq!(count(KickDrum), 1);
        assert_eq!(count(SnareRoll), 1);
        assert_eq!(count(DrumFill), 1);
    }

    #[test]
    fn only_kick_drum_wants_a_downbeat() {
        let rule: Vec<_> = ALL.map(Card::wants_a_downbeat).into();
        assert_eq!(rule, [false, false, true, false, false]);
    }

    #[test]
    fn kinds_and_targets_match_the_deck_table() {
        let kinds: Vec<_> = ALL.map(Card::kind).into();
        use CardKind::*;
        assert_eq!(kinds, [Attack, Skill, Attack, Attack, Skill]);
        let targeted: Vec<_> = ALL.map(Card::has_target).into();
        assert_eq!(targeted, [true, false, true, false, false]);
    }

    #[test]
    fn names_and_text_match_the_deck_table() {
        let names: Vec<_> = ALL.map(Card::name).into();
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
        let text: Vec<_> = ALL.map(Card::text).into();
        assert_eq!(
            text,
            [
                "4 dmg. Perfect +2",
                "4 block. Perfect +2",
                "On 1 or 5: 7+stagger, else 3",
                "2 dmg to every enemy",
                "Evade. Next attack +3",
            ]
        );
        for card in ALL {
            assert!(card.text().len() <= 28, "{}", card.name());
        }
    }
}
