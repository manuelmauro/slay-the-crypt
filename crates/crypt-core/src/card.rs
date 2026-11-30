//! Cards (drummer-starter-deck FR-001).

/// Every card in the demo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Card {
    StickStrike,
    GuardRoll,
    KickDrum,
    SnareRoll,
    DrumFill,
    /// drummer-starter-deck FR-006.
    Rimshot,
    /// drummer-starter-deck FR-007.
    GhostNote,
    /// drummer-starter-deck FR-008.
    Breath,
    /// drummer-starter-deck FR-009.
    CymbalChoke,
}

/// What a card acts on (combat FR-008).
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
pub const SNARE_DAMAGE: u32 = 5;
pub const SNARE_PERFECT: u32 = 2;
pub const FILL_BONUS: u32 = 3;
pub const FILL_BONUS_PERFECT: u32 = 5;
pub const RIMSHOT_DAMAGE: u32 = 6;
pub const RIMSHOT_PERFECT: u32 = 3;
pub const GHOST_BONUS: u32 = 2;
pub const GHOST_BONUS_PERFECT: u32 = 4;
pub const BREATH_DAMAGE: u32 = 2;
/// Breath's damage for each empty slot right before it.
pub const BREATH_PER_REST: u32 = 2;
pub const BREATH_PERFECT: u32 = 2;

impl Card {
    pub const fn kind(self) -> CardKind {
        match self {
            Card::StickStrike | Card::KickDrum | Card::SnareRoll | Card::Rimshot | Card::Breath => {
                CardKind::Attack
            }
            Card::GuardRoll | Card::DrumFill | Card::GhostNote | Card::CymbalChoke => {
                CardKind::Skill
            }
        }
    }

    /// Whether it is aimed at one enemy (combat FR-008).
    pub const fn has_target(self) -> bool {
        matches!(
            self,
            Card::StickStrike | Card::KickDrum | Card::Rimshot | Card::Breath
        )
    }

    /// Its pattern: one entry per slot it covers, `true` for a note
    /// (drummer-starter-deck FR-001).
    pub const fn pattern(self) -> &'static [bool] {
        match self {
            Card::StickStrike
            | Card::Rimshot
            | Card::GhostNote
            | Card::Breath
            | Card::CymbalChoke => &[true],
            Card::GuardRoll | Card::KickDrum => &[true, false],
            Card::SnareRoll => &[true, true, true, true],
            Card::DrumFill => &[true, true],
        }
    }

    /// How many slots it covers.
    pub const fn length(self) -> u8 {
        self.pattern().len() as u8
    }

    /// Whether it must start on a beat: slot 1, 3, 5 or 7
    /// (drummer-starter-deck FR-002).
    pub const fn starts_on_a_beat(self) -> bool {
        matches!(self, Card::KickDrum)
    }

    /// Whether it must sit on an off-beat: slot 2, 4, 6 or 8
    /// (drummer-starter-deck FR-006).
    pub const fn on_an_off_beat(self) -> bool {
        matches!(self, Card::Rimshot)
    }

    /// Whether it must sit right before an enemy note
    /// (drummer-starter-deck FR-009).
    pub const fn before_an_enemy_note(self) -> bool {
        matches!(self, Card::CymbalChoke)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Card::StickStrike => "Stick Strike",
            Card::GuardRoll => "Guard Roll",
            Card::KickDrum => "Kick Drum",
            Card::SnareRoll => "Snare Roll",
            Card::DrumFill => "Drum Fill",
            Card::Rimshot => "Rimshot",
            Card::GhostNote => "Ghost Note",
            Card::Breath => "Breath",
            Card::CymbalChoke => "Cymbal Choke",
        }
    }

    /// One short line of card text (demo FR-010, drummer-starter-deck FR-005).
    pub const fn text(self) -> &'static str {
        match self {
            Card::StickStrike => "4 dmg. Perfect +2",
            Card::GuardRoll => "4 block. Perfect +2",
            Card::KickDrum => "On 1: 7 + stagger. Else 3",
            Card::SnareRoll => "5 dmg to every enemy",
            Card::DrumFill => "Evade. Next attack +3",
            Card::Rimshot => "Off-beat only. 6 dmg",
            Card::GhostNote => "Next card +2 dmg/block",
            Card::Breath => "2 dmg, +2 per rest before",
            Card::CymbalChoke => "Cancel the next enemy note",
        }
    }

    /// The pattern written as in the PRD, `x` for a note and `.` for a rest.
    pub fn pattern_text(self) -> String {
        self.pattern()
            .iter()
            .map(|&note| if note { 'x' } else { '.' })
            .collect()
    }
}

/// The twelve-card starter deck, in deck-list order (drummer-starter-deck FR-001).
pub fn starter_deck() -> Vec<Card> {
    let mut deck = Vec::with_capacity(12);
    deck.extend([Card::StickStrike; 3]);
    deck.extend([Card::GuardRoll; 2]);
    deck.extend([Card::KickDrum, Card::SnareRoll, Card::DrumFill]);
    deck.extend([
        Card::Rimshot,
        Card::GhostNote,
        Card::Breath,
        Card::CymbalChoke,
    ]);
    deck
}

#[cfg(test)]
mod tests {
    use super::Card::*;
    use super::*;

    const ALL: [Card; 9] = [
        StickStrike,
        GuardRoll,
        KickDrum,
        SnareRoll,
        DrumFill,
        Rimshot,
        GhostNote,
        Breath,
        CymbalChoke,
    ];

    #[test]
    fn the_starter_deck_has_the_listed_copies() {
        let deck = starter_deck();
        let count = |c| deck.iter().filter(|&&d| d == c).count();
        assert_eq!(deck.len(), 12);
        let copies: Vec<_> = ALL.map(count).into();
        assert_eq!(copies, [3, 2, 1, 1, 1, 1, 1, 1, 1]);
    }

    #[test]
    fn lengths_and_patterns_match_the_deck_table() {
        let table: Vec<_> = ALL.map(|c| (c.length(), c.pattern_text())).into();
        let t = |n, p: &str| (n, p.to_string());
        assert_eq!(
            table,
            [
                t(1, "x"),
                t(2, "x."),
                t(2, "x."),
                t(4, "xxxx"),
                t(2, "xx"),
                t(1, "x"),
                t(1, "x"),
                t(1, "x"),
                t(1, "x"),
            ]
        );
    }

    #[test]
    fn placement_rules_match_the_deck_table() {
        let beat: Vec<_> = ALL.map(Card::starts_on_a_beat).into();
        let off: Vec<_> = ALL.map(Card::on_an_off_beat).into();
        let before: Vec<_> = ALL.map(Card::before_an_enemy_note).into();
        let only = |card: Card| ALL.map(|c| c == card).to_vec();
        assert_eq!(beat, only(KickDrum));
        assert_eq!(off, only(Rimshot));
        assert_eq!(before, only(CymbalChoke));
    }

    #[test]
    fn kinds_and_targets_match_the_deck_table() {
        let kinds: Vec<_> = ALL.map(Card::kind).into();
        use CardKind::*;
        assert_eq!(
            kinds,
            [
                Attack, Skill, Attack, Attack, Skill, Attack, Skill, Attack, Skill
            ]
        );
        let targeted: Vec<_> = ALL.map(Card::has_target).into();
        assert_eq!(
            targeted,
            [true, false, true, false, false, true, false, true, false]
        );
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
                "Drum Fill",
                "Rimshot",
                "Ghost Note",
                "Breath",
                "Cymbal Choke",
            ]
        );
        let text: Vec<_> = ALL.map(Card::text).into();
        assert_eq!(
            text,
            [
                "4 dmg. Perfect +2",
                "4 block. Perfect +2",
                "On 1: 7 + stagger. Else 3",
                "5 dmg to every enemy",
                "Evade. Next attack +3",
                "Off-beat only. 6 dmg",
                "Next card +2 dmg/block",
                "2 dmg, +2 per rest before",
                "Cancel the next enemy note",
            ]
        );
        for card in ALL {
            assert!(card.text().len() <= 28, "{}", card.name());
        }
    }
}
