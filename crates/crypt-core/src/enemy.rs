//! The Basement's enemies (basement-enemies).

/// The kinds of enemy in the demo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    /// basement-enemies FR-001.
    Bat,
    /// basement-enemies FR-002.
    Skeleton,
    /// basement-enemies FR-003.
    GreenSlime,
    /// basement-enemies FR-005.
    EchoWisp,
    /// basement-enemies FR-006: the boss.
    BoneDrummer,
    /// A test stand-in with plenty of HP that writes no notes.
    #[cfg(test)]
    Dummy,
}

/// What an enemy note does (basement-enemies).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Swoop,
    Strike,
    Splat,
    Echo,
    Call,
}

// basement-enemies FR-001..FR-003.
pub const BAT_HP: u32 = 4;
pub const BAT_DAMAGE: u32 = 2;
pub const SKELETON_HP: u32 = 8;
pub const SKELETON_DAMAGE: u32 = 5;
pub const SLIME_HP: u32 = 6;
pub const SPLAT_DAMAGE: u32 = 4;
pub const WISP_HP: u32 = 7;
pub const ECHO_DAMAGE: u32 = 3;
pub const DRUMMER_HP: u32 = 40;
pub const CALL_DAMAGE: u32 = 2;
/// What an answered call deals to the Bone Drummer.
pub const ANSWER_DAMAGE: u32 = 8;
/// The drum solo's damage in each phase.
pub const SOLO_DAMAGE: [u32; 2] = [6, 9];
/// The Bone Drummer's calls in each phase, one per turn, looping.
const CALLS: [&[&[u8]]; 2] = [
    &[&[1, 3], &[1, 2], &[2, 4]],
    &[&[1, 2, 4], &[1, 2, 3, 4], &[2, 3, 4], &[1, 3, 4]],
];
/// How far after its call the answer is played.
pub const ANSWER_OFFSET: u8 = 4;
/// The slots of the Bat's Swoop, turn by turn (basement-enemies FR-001).
const BAT_SWOOPS: [u8; 2] = [3, 6];
/// The slot of the Slime's SPLAT, on every other turn (basement-enemies FR-003).
pub const SPLAT_SLOT: u8 = 7;

impl EnemyKind {
    pub fn max_hp(self) -> u32 {
        match self {
            EnemyKind::Bat => BAT_HP,
            EnemyKind::Skeleton => SKELETON_HP,
            EnemyKind::GreenSlime => SLIME_HP,
            EnemyKind::EchoWisp => WISP_HP,
            EnemyKind::BoneDrummer => DRUMMER_HP,
            #[cfg(test)]
            EnemyKind::Dummy => 99,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Bat => "Bat",
            EnemyKind::Skeleton => "Skeleton",
            EnemyKind::GreenSlime => "Green Slime",
            EnemyKind::EchoWisp => "Echo Wisp",
            EnemyKind::BoneDrummer => "Bone Drummer",
            #[cfg(test)]
            EnemyKind::Dummy => "Dummy",
        }
    }
}

impl EnemyKind {
    /// The name on its staff cells, short enough for one (onboarding FR-008).
    pub fn short_name(self) -> &'static str {
        match self {
            EnemyKind::GreenSlime => "Slime",
            EnemyKind::EchoWisp => "Wisp",
            EnemyKind::BoneDrummer => "Drummer",
            other => other.name(),
        }
    }
}

impl Move {
    pub fn damage(self) -> u32 {
        match self {
            Move::Swoop => BAT_DAMAGE,
            Move::Strike => SKELETON_DAMAGE,
            Move::Splat => SPLAT_DAMAGE,
            Move::Echo => ECHO_DAMAGE,
            Move::Call => CALL_DAMAGE,
        }
    }

    /// Whether the parry key answers it (basement-enemies FR-003).
    pub fn parryable(self) -> bool {
        self != Move::Splat
    }

    pub fn name(self) -> &'static str {
        match self {
            Move::Swoop => "Swoop",
            Move::Strike => "Strike",
            Move::Splat => "SPLAT",
            Move::Echo => "Echo",
            Move::Call => "Call",
        }
    }
}

/// An enemy placed in a room (basement-encounters). `phase` is the step of
/// its plan it uses on turn 1; `slot` is where a Skeleton strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpec {
    pub kind: EnemyKind,
    pub phase: usize,
    pub slot: u8,
}

impl EnemySpec {
    pub const fn bat(phase: usize) -> Self {
        EnemySpec {
            kind: EnemyKind::Bat,
            phase,
            slot: 0,
        }
    }

    pub const fn skeleton(slot: u8) -> Self {
        EnemySpec {
            kind: EnemyKind::Skeleton,
            phase: 0,
            slot,
        }
    }

    pub const fn slime(phase: usize) -> Self {
        EnemySpec {
            kind: EnemyKind::GreenSlime,
            phase,
            slot: 0,
        }
    }

    pub const fn bone_drummer() -> Self {
        EnemySpec {
            kind: EnemyKind::BoneDrummer,
            phase: 0,
            slot: 0,
        }
    }

    pub const fn wisp() -> Self {
        EnemySpec {
            kind: EnemyKind::EchoWisp,
            phase: 0,
            slot: 0,
        }
    }
}

/// An enemy's index in its room's list; stable for the whole room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnemyId(pub usize);

/// An enemy during a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enemy {
    pub id: EnemyId,
    pub kind: EnemyKind,
    pub hp: u32,
    /// Its phase plus the turns that have passed: the step of its plan.
    step: usize,
    slot: u8,
    /// Staggered this measure (drummer-starter-deck FR-002).
    pub staggered: bool,
    /// The Bone Drummer's phase this turn, 0 or 1, decided at the start of
    /// the turn (basement-enemies FR-006).
    stage: usize,
}

impl Enemy {
    pub fn new(id: EnemyId, spec: EnemySpec) -> Self {
        Enemy {
            id,
            kind: spec.kind,
            hp: spec.kind.max_hp(),
            step: spec.phase,
            slot: spec.slot,
            staggered: false,
            stage: 0,
        }
    }

    /// The Bone Drummer's call slots this turn (basement-enemies FR-006).
    fn call(&self) -> &'static [u8] {
        let calls = CALLS[self.stage];
        calls[self.step % calls.len()]
    }

    /// Where the call must be answered, or nothing for any other enemy
    /// (basement-enemies FR-006).
    pub fn answer_slots(&self) -> Vec<u8> {
        if self.kind != EnemyKind::BoneDrummer {
            return Vec::new();
        }
        self.call().iter().map(|s| s + ANSWER_OFFSET).collect()
    }

    /// Whether the Bone Drummer is in its second phase this turn.
    pub fn in_second_phase(&self) -> bool {
        self.stage == 1
    }

    /// What an unanswered call deals to the player this turn.
    pub fn solo_damage(&self) -> u32 {
        SOLO_DAMAGE[self.stage]
    }

    /// The notes it writes on the staff this turn (basement-enemies).
    pub fn notes(&self) -> Vec<(u8, Move)> {
        match self.kind {
            EnemyKind::Bat => vec![(BAT_SWOOPS[self.step % 2], Move::Swoop)],
            EnemyKind::Skeleton => vec![(self.slot, Move::Strike)],
            EnemyKind::GreenSlime if self.step % 2 == 1 => vec![(SPLAT_SLOT, Move::Splat)],
            EnemyKind::BoneDrummer => self.call().iter().map(|&s| (s, Move::Call)).collect(),
            _ => Vec::new(),
        }
    }

    /// Whether its notes follow the player's composition instead of a plan
    /// (basement-enemies FR-005). Its note is written by the fight.
    pub fn is_reactive(&self) -> bool {
        self.kind == EnemyKind::EchoWisp
    }

    /// Whether it is a Slime winding up this turn.
    pub fn winding_up(&self) -> bool {
        self.kind == EnemyKind::GreenSlime && self.notes().is_empty()
    }

    /// Moves its plan on to the next turn.
    pub fn next_turn(&mut self) {
        self.step += 1;
        self.staggered = false;
        // basement-enemies FR-006: half HP or less starts the second phase.
        if self.kind == EnemyKind::BoneDrummer && self.hp * 2 <= DRUMMER_HP {
            self.stage = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_fit_a_staff_cell() {
        assert_eq!(EnemyKind::Bat.short_name(), "Bat");
        assert_eq!(EnemyKind::Skeleton.short_name(), "Skeleton");
        assert_eq!(EnemyKind::GreenSlime.short_name(), "Slime");
        assert_eq!(EnemyKind::EchoWisp.short_name(), "Wisp");
        assert_eq!(EnemyKind::BoneDrummer.short_name(), "Drummer");
    }

    fn plan(spec: EnemySpec, turns: usize) -> Vec<Vec<(u8, Move)>> {
        let mut e = Enemy::new(EnemyId(0), spec);
        (0..turns)
            .map(|_| {
                let notes = e.notes();
                e.next_turn();
                notes
            })
            .collect()
    }

    #[test]
    fn the_bat_alternates_its_swoop_between_slots_three_and_six() {
        use Move::Swoop;
        assert_eq!(
            plan(EnemySpec::bat(0), 3),
            [vec![(3, Swoop)], vec![(6, Swoop)], vec![(3, Swoop)]]
        );
        assert_eq!(plan(EnemySpec::bat(1), 1), [vec![(6, Swoop)]]);
    }

    #[test]
    fn the_skeleton_strikes_on_its_slot_every_turn() {
        assert_eq!(
            plan(EnemySpec::skeleton(5), 2),
            [vec![(5, Move::Strike)], vec![(5, Move::Strike)]]
        );
    }

    #[test]
    fn the_slime_winds_up_then_splats() {
        let mut slime = Enemy::new(EnemyId(0), EnemySpec::slime(0));
        assert!(slime.winding_up());
        assert!(slime.notes().is_empty());
        slime.next_turn();
        assert!(!slime.winding_up());
        assert_eq!(slime.notes(), [(7, Move::Splat)]);
        assert!(!Enemy::new(EnemyId(0), EnemySpec::bat(0)).winding_up());
    }

    #[test]
    fn a_stagger_lasts_until_the_next_turn() {
        let mut e = Enemy::new(EnemyId(0), EnemySpec::skeleton(5));
        e.staggered = true;
        e.next_turn();
        assert!(!e.staggered);
    }

    #[test]
    fn only_the_echo_wisp_is_reactive_and_writes_no_planned_notes() {
        let wisp = Enemy::new(EnemyId(0), EnemySpec::wisp());
        assert!(wisp.is_reactive());
        assert!(wisp.notes().is_empty());
        assert!(!wisp.winding_up());
        assert!(!Enemy::new(EnemyId(0), EnemySpec::bat(0)).is_reactive());
        assert_eq!((Move::Echo.name(), Move::Echo.damage()), ("Echo", 3));
        assert!(Move::Echo.parryable());
    }

    #[test]
    fn moves_deal_their_damage_and_only_splat_cannot_be_parried() {
        let table: Vec<_> = [Move::Swoop, Move::Strike, Move::Splat]
            .map(|m| (m.name(), m.damage(), m.parryable()))
            .into();
        assert_eq!(
            table,
            [("Swoop", 2, true), ("Strike", 5, true), ("SPLAT", 4, false)]
        );
    }

    #[test]
    fn enemies_are_named_as_in_the_prd() {
        let table: Vec<_> = [
            EnemyKind::Bat,
            EnemyKind::Skeleton,
            EnemyKind::GreenSlime,
            EnemyKind::EchoWisp,
        ]
        .map(|k| (k.name(), k.max_hp()))
        .into();
        assert_eq!(
            table,
            [
                ("Bat", 4),
                ("Skeleton", 8),
                ("Green Slime", 6),
                ("Echo Wisp", 7)
            ]
        );
    }

    // basement-enemies FR-006

    fn drummer() -> Enemy {
        Enemy::new(EnemyId(0), EnemySpec::bone_drummer())
    }

    fn calls(e: &mut Enemy, turns: usize) -> Vec<Vec<u8>> {
        (0..turns)
            .map(|_| {
                let slots = e.notes().iter().map(|&(s, _)| s).collect();
                e.next_turn();
                slots
            })
            .collect()
    }

    #[test]
    fn the_bone_drummer_loops_its_first_phase_calls() {
        let mut e = drummer();
        assert_eq!((e.kind.name(), e.hp), ("Bone Drummer", 40));
        assert!(e.notes().iter().all(|&(_, m)| m == Move::Call));
        assert_eq!(
            calls(&mut e, 4),
            [vec![1, 3], vec![1, 2], vec![2, 4], vec![1, 3]]
        );
        assert_eq!((Move::Call.name(), Move::Call.damage()), ("Call", 2));
        assert!(Move::Call.parryable());
    }

    #[test]
    fn the_answer_is_the_call_four_slots_later() {
        let e = drummer();
        assert_eq!(e.answer_slots(), [5, 7]);
        assert_eq!(e.solo_damage(), 6);
        assert!(
            Enemy::new(EnemyId(0), EnemySpec::skeleton(1))
                .answer_slots()
                .is_empty()
        );
    }

    #[test]
    fn at_half_hp_the_next_turn_uses_the_second_phase() {
        let mut e = drummer();
        e.hp = 21;
        e.next_turn();
        assert!(!e.in_second_phase());
        assert_eq!(e.answer_slots(), [5, 6], "phase 1, step 1");
        e.hp = 20;
        assert_eq!(e.answer_slots(), [5, 6], "decided at the start of the turn");
        e.next_turn();
        assert!(e.in_second_phase());
        assert_eq!(e.solo_damage(), 9);
        // Step 2 of the second phase's list.
        assert_eq!(
            calls(&mut e, 3),
            [vec![2, 3, 4], vec![1, 3, 4], vec![1, 2, 4]]
        );
        assert_eq!(calls(&mut e, 1), [vec![1, 2, 3, 4]]);
    }
}
