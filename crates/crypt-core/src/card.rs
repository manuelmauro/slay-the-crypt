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
    /// card-rewards FR-008.
    Backbeat,
    /// card-rewards FR-009.
    SteadyHands,
    /// card-rewards FR-010.
    Crescendo,
    /// card-rewards FR-011.
    LockIn,
    /// card-rewards FR-012.
    Upstroke,
    /// card-rewards FR-013.
    Push,
    /// card-rewards FR-014.
    Clave,
    /// card-rewards FR-015.
    Sidestick,
    /// card-rewards FR-016.
    Cowbell,
    /// card-rewards FR-017.
    CrossStick,
}

/// The reward pool's styles (card-rewards FR-002).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Groove,
    Syncopation,
    Control,
}

impl Style {
    /// In the order an offer shows them (card-rewards FR-003).
    pub const ALL: [Style; 3] = [Style::Groove, Style::Syncopation, Style::Control];

    pub const fn name(self) -> &'static str {
        match self {
            Style::Groove => "Groove",
            Style::Syncopation => "Syncopation",
            Style::Control => "Control",
        }
    }

    /// The style's cards in the reward pool (card-rewards FR-002).
    pub const fn pool(self) -> &'static [Card] {
        match self {
            Style::Groove => &[
                Card::GhostNote,
                Card::Backbeat,
                Card::SteadyHands,
                Card::Crescendo,
                Card::LockIn,
            ],
            Style::Syncopation => &[
                Card::Rimshot,
                Card::Breath,
                Card::Upstroke,
                Card::Push,
                Card::Clave,
            ],
            Style::Control => &[
                Card::CymbalChoke,
                Card::Sidestick,
                Card::Cowbell,
                Card::CrossStick,
            ],
        }
    }
}

/// The button a card's notes are played with. The starter deck's attacks
/// and skills have one each; reward attacks and skills add one each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardColor {
    /// Starter attacks.
    Red,
    /// Starter skills.
    Blue,
    /// Reward attacks.
    Yellow,
    /// Reward skills.
    Green,
}

impl CardColor {
    pub const ALL: [CardColor; 4] = [
        CardColor::Red,
        CardColor::Blue,
        CardColor::Yellow,
        CardColor::Green,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            CardColor::Red => "red",
            CardColor::Blue => "blue",
            CardColor::Yellow => "yellow",
            CardColor::Green => "green",
        }
    }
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
// card-rewards FR-008..FR-017.
pub const BACKBEAT_DAMAGE: u32 = 3;
/// Backbeat's damage for each Groove tier above ×1.
pub const BACKBEAT_PER_TIER: u32 = 2;
pub const BACKBEAT_PERFECT: u32 = 2;
pub const STEADY_BLOCK: u32 = 3;
pub const STEADY_PER_TIER: u32 = 2;
pub const STEADY_PERFECT: u32 = 2;
pub const CRESCENDO_DAMAGE: u32 = 5;
pub const CRESCENDO_CLEAN_DAMAGE: u32 = 10;
pub const CRESCENDO_PERFECT: u32 = 2;
pub const UPSTROKE_DAMAGE: u32 = 9;
pub const UPSTROKE_PERFECT: u32 = 4;
pub const PUSH_DAMAGE: u32 = 10;
pub const PUSH_PERFECT: u32 = 3;
/// HP lost when Push fails.
pub const PUSH_BACKFIRE: u32 = 3;
pub const CLAVE_DAMAGE: u32 = 15;
pub const CLAVE_PERFECT: u32 = 5;
pub const SIDESTICK_BONUS: u32 = 3;
pub const SIDESTICK_BONUS_PERFECT: u32 = 5;
pub const COWBELL_DAMAGE: u32 = 2;
pub const COWBELL_PERFECT: u32 = 2;
pub const CROSS_STICK_BLOCK: u32 = 2;
pub const CROSS_STICK_BLOCK_PERFECT: u32 = 3;

impl Card {
    pub const fn kind(self) -> CardKind {
        match self {
            Card::GuardRoll
            | Card::DrumFill
            | Card::GhostNote
            | Card::CymbalChoke
            | Card::SteadyHands
            | Card::LockIn
            | Card::Sidestick
            | Card::CrossStick => CardKind::Skill,
            _ => CardKind::Attack,
        }
    }

    /// Whether it is aimed at one enemy (combat FR-008).
    pub const fn has_target(self) -> bool {
        matches!(self.kind(), CardKind::Attack) && !matches!(self, Card::SnareRoll)
    }

    /// Its pattern: one entry per slot it covers, `true` for a note
    /// (drummer-starter-deck FR-001).
    pub const fn pattern(self) -> &'static [bool] {
        match self {
            Card::StickStrike
            | Card::Rimshot
            | Card::GhostNote
            | Card::Breath
            | Card::CymbalChoke
            | Card::Backbeat
            | Card::LockIn
            | Card::Push
            | Card::Sidestick => &[true],
            Card::GuardRoll | Card::KickDrum | Card::SteadyHands | Card::Cowbell => &[true, false],
            Card::Crescendo => &[true, true, true],
            Card::Upstroke => &[false, true, false, true],
            Card::Clave => &[true, false, false, true, false, false, true, false],
            Card::CrossStick => &[true, true],
            Card::SnareRoll => &[true, true, true, true],
            Card::DrumFill => &[true, true],
        }
    }

    /// How many slots it covers.
    pub const fn length(self) -> u8 {
        self.pattern().len() as u8
    }

    /// Whether it must start on an odd beat: slot 1, 3, 5 or 7
    /// (drummer-starter-deck FR-002, card-rewards FR-012).
    pub const fn starts_on_a_beat(self) -> bool {
        matches!(self, Card::KickDrum | Card::Upstroke)
    }

    /// Whether it must sit on an even beat: slot 2, 4, 6 or 8
    /// (drummer-starter-deck FR-006, card-rewards FR-013).
    pub const fn on_an_off_beat(self) -> bool {
        matches!(self, Card::Rimshot | Card::Push)
    }

    /// Whether it must sit on beat 3 or 7: slot 3 or 7 (card-rewards FR-008).
    pub const fn on_the_backbeat(self) -> bool {
        matches!(self, Card::Backbeat)
    }

    /// Its style in the reward pool, or `None` for a starter card
    /// (card-rewards FR-002).
    pub fn style(self) -> Option<Style> {
        Style::ALL.into_iter().find(|s| s.pool().contains(&self))
    }

    /// The button its notes are played with: by kind, and by whether it is
    /// a starter card or a reward.
    pub fn color(self) -> CardColor {
        match (self.style().is_none(), self.kind()) {
            (true, CardKind::Attack) => CardColor::Red,
            (true, CardKind::Skill) => CardColor::Blue,
            (false, CardKind::Attack) => CardColor::Yellow,
            (false, CardKind::Skill) => CardColor::Green,
        }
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
            Card::Backbeat => "Backbeat",
            Card::SteadyHands => "Steady Hands",
            Card::Crescendo => "Crescendo",
            Card::LockIn => "Lock In",
            Card::Upstroke => "Upstroke",
            Card::Push => "Push",
            Card::Clave => "Clave",
            Card::Sidestick => "Sidestick",
            Card::Cowbell => "Cowbell",
            Card::CrossStick => "Cross Stick",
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
            Card::Rimshot => "Even beats only. 6 dmg",
            Card::GhostNote => "Next card +2 dmg/block",
            Card::Breath => "2 dmg, +2 per rest before",
            Card::CymbalChoke => "Cancel the next enemy note",
            Card::Backbeat => "Beat 3/7. 3 dmg, +2/Groove",
            Card::SteadyHands => "3 block, +2 per Groove tier",
            Card::Crescendo => "5 dmg. Clean so far: 10",
            Card::LockIn => "Groove can't fall this turn",
            Card::Upstroke => "Starts on an odd beat. 9 dmg",
            Card::Push => "Even beat. 10 dmg; miss -3HP",
            Card::Clave => "15 dmg. Fills the staff",
            Card::Sidestick => "Parries deal +3 back",
            Card::Cowbell => "2 dmg and stagger",
            Card::CrossStick => "2 block per enemy note left",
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

    const ALL: [Card; 19] = [
        StickStrike,
        GuardRoll,
        KickDrum,
        SnareRoll,
        DrumFill,
        Rimshot,
        GhostNote,
        Breath,
        CymbalChoke,
        Backbeat,
        SteadyHands,
        Crescendo,
        LockIn,
        Upstroke,
        Push,
        Clave,
        Sidestick,
        Cowbell,
        CrossStick,
    ];

    #[test]
    fn the_starter_deck_has_the_listed_copies() {
        let deck = starter_deck();
        let count = |c| deck.iter().filter(|&&d| d == c).count();
        assert_eq!(deck.len(), 10);
        let copies: Vec<_> = ALL.map(count).into();
        let mut expected = vec![4, 3, 1, 1, 1];
        expected.resize(ALL.len(), 0);
        assert_eq!(copies, expected);
    }

    #[test]
    fn the_pool_holds_every_non_starter_card_once_by_style() {
        use Style::*;
        let styles: Vec<_> = ALL.map(Card::style).into();
        let mut expected = vec![None; 5];
        expected.extend(
            [
                Syncopation,
                Groove,
                Syncopation,
                Control,
                Groove,
                Groove,
                Groove,
                Groove,
                Syncopation,
                Syncopation,
                Syncopation,
                Control,
                Control,
                Control,
            ]
            .map(Some),
        );
        assert_eq!(styles, expected);
        let sizes = Style::ALL.map(|s| s.pool().len());
        assert_eq!(sizes, [5, 5, 4]);
        let names = Style::ALL.map(Style::name);
        assert_eq!(names, ["Groove", "Syncopation", "Control"]);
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
                t(1, "x"),
                t(2, "x."),
                t(3, "xxx"),
                t(1, "x"),
                t(4, ".x.x"),
                t(1, "x"),
                t(8, "x..x..x."),
                t(1, "x"),
                t(2, "x."),
                t(2, "xx"),
            ]
        );
    }

    #[test]
    fn placement_rules_match_the_deck_table() {
        let beat: Vec<_> = ALL.map(Card::starts_on_a_beat).into();
        let off: Vec<_> = ALL.map(Card::on_an_off_beat).into();
        let back: Vec<_> = ALL.map(Card::on_the_backbeat).into();
        let before: Vec<_> = ALL.map(Card::before_an_enemy_note).into();
        let only = |cards: &[Card]| ALL.map(|c| cards.contains(&c)).to_vec();
        assert_eq!(beat, only(&[KickDrum, Upstroke]));
        assert_eq!(off, only(&[Rimshot, Push]));
        assert_eq!(back, only(&[Backbeat]));
        assert_eq!(before, only(&[CymbalChoke]));
    }

    #[test]
    fn the_starter_deck_uses_two_colours_and_rewards_add_two() {
        let starter: std::collections::HashSet<_> =
            starter_deck().into_iter().map(Card::color).collect();
        assert_eq!(starter, [CardColor::Red, CardColor::Blue].into());
        for card in ALL {
            let expected = match (card.style().is_some(), card.kind()) {
                (false, CardKind::Attack) => CardColor::Red,
                (false, CardKind::Skill) => CardColor::Blue,
                (true, CardKind::Attack) => CardColor::Yellow,
                (true, CardKind::Skill) => CardColor::Green,
            };
            assert_eq!(card.color(), expected, "{}", card.name());
        }
        assert_eq!(Upstroke.color(), CardColor::Yellow);
        assert_eq!(Sidestick.color(), CardColor::Green);
    }

    #[test]
    fn kinds_and_targets_match_the_deck_table() {
        let skills = [
            GuardRoll,
            DrumFill,
            GhostNote,
            CymbalChoke,
            SteadyHands,
            LockIn,
            Sidestick,
            CrossStick,
        ];
        let kinds: Vec<_> = ALL.map(Card::kind).into();
        let expected: Vec<_> = ALL
            .map(|c| {
                if skills.contains(&c) {
                    CardKind::Skill
                } else {
                    CardKind::Attack
                }
            })
            .into();
        assert_eq!(kinds, expected);
        let targeted: Vec<_> = ALL.map(Card::has_target).into();
        let expected: Vec<_> = ALL.map(|c| !skills.contains(&c) && c != SnareRoll).into();
        assert_eq!(targeted, expected);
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
                "Backbeat",
                "Steady Hands",
                "Crescendo",
                "Lock In",
                "Upstroke",
                "Push",
                "Clave",
                "Sidestick",
                "Cowbell",
                "Cross Stick",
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
                "Even beats only. 6 dmg",
                "Next card +2 dmg/block",
                "2 dmg, +2 per rest before",
                "Cancel the next enemy note",
                "Beat 3/7. 3 dmg, +2/Groove",
                "3 block, +2 per Groove tier",
                "5 dmg. Clean so far: 10",
                "Groove can't fall this turn",
                "Starts on an odd beat. 9 dmg",
                "Even beat. 10 dmg; miss -3HP",
                "15 dmg. Fills the staff",
                "Parries deal +3 back",
                "2 dmg and stagger",
                "2 block per enemy note left",
            ]
        );
        for card in ALL {
            assert!(card.text().len() <= 28, "{}", card.name());
        }
    }
}
