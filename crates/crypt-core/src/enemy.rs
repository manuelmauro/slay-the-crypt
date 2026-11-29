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
}

// basement-enemies FR-001..FR-003.
pub const BAT_HP: u32 = 6;
pub const BAT_DAMAGE: u32 = 2;
pub const SKELETON_HP: u32 = 14;
pub const SKELETON_DAMAGE: u32 = 5;
pub const SLIME_HP: u32 = 20;
pub const SPLAT_DAMAGE: u32 = 4;
/// The slots of the Bat's Swoops, round by round (basement-enemies FR-001).
const BAT_SWOOPS: [[u8; 2]; 2] = [[2, 6], [1, 5]];
/// The slot of the Slime's SPLAT, on every other round (basement-enemies FR-003).
const SPLAT_SLOT: u8 = 7;

impl EnemyKind {
    pub fn max_hp(self) -> u32 {
        match self {
            EnemyKind::Bat => BAT_HP,
            EnemyKind::Skeleton => SKELETON_HP,
            EnemyKind::GreenSlime => SLIME_HP,
            #[cfg(test)]
            EnemyKind::Dummy => 99,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Bat => "Bat",
            EnemyKind::Skeleton => "Skeleton",
            EnemyKind::GreenSlime => "Green Slime",
            #[cfg(test)]
            EnemyKind::Dummy => "Dummy",
        }
    }
}

impl Move {
    pub fn damage(self) -> u32 {
        match self {
            Move::Swoop => BAT_DAMAGE,
            Move::Strike => SKELETON_DAMAGE,
            Move::Splat => SPLAT_DAMAGE,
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
        }
    }
}

/// An enemy placed in a room (basement-encounters). `phase` is the step of
/// its plan it uses in round 1; `slots` are where a Skeleton strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpec {
    pub kind: EnemyKind,
    pub phase: usize,
    pub slots: [u8; 2],
}

impl EnemySpec {
    pub const fn bat(phase: usize) -> Self {
        EnemySpec {
            kind: EnemyKind::Bat,
            phase,
            slots: [0, 0],
        }
    }

    pub const fn skeleton(slots: [u8; 2]) -> Self {
        EnemySpec {
            kind: EnemyKind::Skeleton,
            phase: 0,
            slots,
        }
    }

    pub const fn slime(phase: usize) -> Self {
        EnemySpec {
            kind: EnemyKind::GreenSlime,
            phase,
            slots: [0, 0],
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
    /// Its phase plus the rounds that have passed: the step of its plan.
    step: usize,
    slots: [u8; 2],
    /// Staggered this round (drummer-starter-deck FR-002).
    pub staggered: bool,
}

impl Enemy {
    pub fn new(id: EnemyId, spec: EnemySpec) -> Self {
        Enemy {
            id,
            kind: spec.kind,
            hp: spec.kind.max_hp(),
            step: spec.phase,
            slots: spec.slots,
            staggered: false,
        }
    }

    /// The notes it writes on the timeline this round (basement-enemies).
    pub fn notes(&self) -> Vec<(u8, Move)> {
        match self.kind {
            EnemyKind::Bat => BAT_SWOOPS[self.step % 2]
                .map(|slot| (slot, Move::Swoop))
                .into(),
            EnemyKind::Skeleton => self.slots.map(|slot| (slot, Move::Strike)).into(),
            EnemyKind::GreenSlime if self.step % 2 == 1 => vec![(SPLAT_SLOT, Move::Splat)],
            _ => Vec::new(),
        }
    }

    /// Whether it is a Slime winding up this round.
    pub fn winding_up(&self) -> bool {
        self.kind == EnemyKind::GreenSlime && self.notes().is_empty()
    }

    /// Moves its plan on to the next round.
    pub fn next_round(&mut self) {
        self.step += 1;
        self.staggered = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(spec: EnemySpec, rounds: usize) -> Vec<Vec<(u8, Move)>> {
        let mut e = Enemy::new(EnemyId(0), spec);
        (0..rounds)
            .map(|_| {
                let notes = e.notes();
                e.next_round();
                notes
            })
            .collect()
    }

    #[test]
    fn the_bat_alternates_its_swoops_between_two_and_six_and_one_and_five() {
        use Move::Swoop;
        assert_eq!(
            plan(EnemySpec::bat(0), 3),
            [
                vec![(2, Swoop), (6, Swoop)],
                vec![(1, Swoop), (5, Swoop)],
                vec![(2, Swoop), (6, Swoop)]
            ]
        );
        assert_eq!(plan(EnemySpec::bat(1), 1), [vec![(1, Swoop), (5, Swoop)]]);
    }

    #[test]
    fn the_skeleton_strikes_on_its_two_slots_every_round() {
        let strikes = vec![(4, Move::Strike), (8, Move::Strike)];
        assert_eq!(
            plan(EnemySpec::skeleton([4, 8]), 2),
            [strikes.clone(), strikes]
        );
    }

    #[test]
    fn the_slime_winds_up_then_splats() {
        let mut slime = Enemy::new(EnemyId(0), EnemySpec::slime(0));
        assert!(slime.winding_up());
        assert!(slime.notes().is_empty());
        slime.next_round();
        assert!(!slime.winding_up());
        assert_eq!(slime.notes(), [(7, Move::Splat)]);
        assert!(!Enemy::new(EnemyId(0), EnemySpec::bat(0)).winding_up());
    }

    #[test]
    fn a_stagger_lasts_until_the_next_round() {
        let mut e = Enemy::new(EnemyId(0), EnemySpec::skeleton([4, 8]));
        e.staggered = true;
        e.next_round();
        assert!(!e.staggered);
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
        let table: Vec<_> = [EnemyKind::Bat, EnemyKind::Skeleton, EnemyKind::GreenSlime]
            .map(|k| (k.name(), k.max_hp()))
            .into();
        assert_eq!(table, [("Bat", 6), ("Skeleton", 14), ("Green Slime", 20)]);
    }
}
