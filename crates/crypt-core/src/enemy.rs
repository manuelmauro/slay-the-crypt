//! The Basement's enemies (basement-enemies).

use crate::grid::{Dir, Pos};

/// Whether a Skeleton's beat 1 is a Step or a Pause (basement-enemies FR-002).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkeletonPhase {
    StepFirst,
    PauseFirst,
}

/// An enemy's kind, carrying the pattern data the room gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    /// basement-enemies FR-001. `flight` is the looping list of directions.
    Bat { flight: Vec<Dir> },
    /// basement-enemies FR-002.
    Skeleton { phase: SkeletonPhase },
    /// basement-enemies FR-003.
    GreenSlime,
}

// basement-enemies FR-001..FR-003.
pub const BAT_HP: u32 = 4;
pub const BAT_DAMAGE: u32 = 2;
pub const SKELETON_HP: u32 = 8;
pub const SKELETON_DAMAGE: u32 = 4;
pub const SLIME_HP: u32 = 6;
pub const SPLAT_DAMAGE: u32 = 3;

impl EnemyKind {
    pub fn max_hp(&self) -> u32 {
        match self {
            EnemyKind::Bat { .. } => BAT_HP,
            EnemyKind::Skeleton { .. } => SKELETON_HP,
            EnemyKind::GreenSlime => SLIME_HP,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            EnemyKind::Bat { .. } => "Bat",
            EnemyKind::Skeleton { .. } => "Skeleton",
            EnemyKind::GreenSlime => "Green Slime",
        }
    }
}

/// An enemy placed in a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnemySpec {
    pub kind: EnemyKind,
    pub at: Pos,
}

/// What an enemy will do on the next beat (combat FR-015).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    /// A Bat's flight in this direction.
    Fly(Dir),
    /// A Skeleton's Step towards the player, from where they stand now.
    Step,
    /// A Skeleton's Step that would hit the player.
    Strike,
    Pause,
    Idle,
    WindUp,
    Splat,
}

/// A telegraph: an enemy's next action, and whether it would damage the
/// player if nobody moved (combat FR-015).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Telegraph {
    pub enemy: EnemyId,
    pub intent: Intent,
    pub warning: bool,
}

/// An enemy's position in its room's list; stable for the whole room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnemyId(pub usize);

/// An enemy during a fight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enemy {
    pub id: EnemyId,
    pub kind: EnemyKind,
    pub pos: Pos,
    pub hp: u32,
}

/// Whether a Skeleton with this phase Steps on room beat `beat` (basement-enemies FR-002).
pub fn skeleton_steps(phase: SkeletonPhase, beat: u32) -> bool {
    let odd = beat % 2 == 1;
    match phase {
        SkeletonPhase::StepFirst => odd,
        SkeletonPhase::PauseFirst => !odd,
    }
}

/// A Bat's direction on room beat `beat` (basement-enemies FR-001).
pub fn bat_direction(flight: &[Dir], beat: u32) -> Dir {
    flight[(beat as usize - 1) % flight.len()]
}

/// The tile a Skeleton steps to, preferring the axis with the greater
/// distance, vertical on a tie, then the other axis if it also closes in
/// (basement-enemies FR-002). `free` says whether a tile can be entered.
pub fn skeleton_step(from: Pos, target: Pos, free: impl Fn(Pos) -> bool) -> Option<Pos> {
    let (fc, fr) = from.coords();
    let (tc, tr) = target.coords();
    let (dc, dr) = (tc - fc, tr - fr);
    let toward = |delta: i8, less: Dir, more: Dir| match delta.signum() {
        1 => Some(more),
        -1 => Some(less),
        _ => None,
    };
    let vertical = toward(dr, Dir::Up, Dir::Down);
    let horizontal = toward(dc, Dir::Left, Dir::Right);
    let (first, second) = if dr.abs() >= dc.abs() {
        (vertical, horizontal)
    } else {
        (horizontal, vertical)
    };
    [first, second]
        .into_iter()
        .flatten()
        .filter_map(|d| from.step(d))
        .find(|&p| free(p))
}

/// The four tiles a Green Slime's SPLAT hits (basement-enemies FR-003).
pub fn splat_tiles(at: Pos) -> impl Iterator<Item = Pos> {
    Dir::ALL.into_iter().filter_map(move |d| at.step(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_phase_alternates_from_beat_one() {
        use SkeletonPhase::*;
        assert!(skeleton_steps(StepFirst, 1));
        assert!(!skeleton_steps(StepFirst, 2));
        assert!(skeleton_steps(StepFirst, 3));
        assert!(!skeleton_steps(PauseFirst, 1));
        assert!(skeleton_steps(PauseFirst, 2));
    }

    #[test]
    fn bat_flight_loops() {
        let flight = [Dir::Down, Dir::Left, Dir::Up];
        assert_eq!(bat_direction(&flight, 1), Dir::Down);
        assert_eq!(bat_direction(&flight, 3), Dir::Up);
        assert_eq!(bat_direction(&flight, 4), Dir::Down);
        assert_eq!(bat_direction(&flight, 5), Dir::Left);
    }

    #[test]
    fn skeleton_steps_along_the_longer_axis() {
        // D1 towards C5: one column, four rows, so it goes down.
        // Wrong-answer: horizontal first, which would reach C1.
        let to = skeleton_step(Pos::at('D', 1), Pos::at('C', 5), |_| true);
        assert_eq!(to, Some(Pos::at('D', 2)));
        // A1 towards E2: four columns, one row, so it goes right.
        let to = skeleton_step(Pos::at('A', 1), Pos::at('E', 2), |_| true);
        assert_eq!(to, Some(Pos::at('B', 1)));
    }

    #[test]
    fn skeleton_breaks_ties_vertically() {
        let to = skeleton_step(Pos::at('B', 2), Pos::at('D', 4), |_| true);
        assert_eq!(to, Some(Pos::at('B', 3)));
    }

    #[test]
    fn skeleton_falls_back_to_the_other_axis_only_if_it_closes_in() {
        let blocked = Pos::at('B', 3);
        let to = skeleton_step(Pos::at('B', 2), Pos::at('D', 4), |p| p != blocked);
        assert_eq!(to, Some(Pos::at('C', 2)));
        // Same column as the target: no other axis that closes in, so it stays.
        let to = skeleton_step(Pos::at('C', 1), Pos::at('C', 4), |p| p != Pos::at('C', 2));
        assert_eq!(to, None);
    }

    #[test]
    fn splat_hits_the_four_adjacent_tiles_on_the_board() {
        let mut tiles: Vec<_> = splat_tiles(Pos::at('B', 3)).collect();
        tiles.sort_by_key(|p| p.coords());
        assert_eq!(
            tiles,
            vec![
                Pos::at('A', 3),
                Pos::at('B', 2),
                Pos::at('B', 4),
                Pos::at('C', 3)
            ]
        );
        assert_eq!(splat_tiles(Pos::at('A', 1)).count(), 2);
    }

    #[test]
    fn skeleton_steps_up_and_left_towards_a_player_above() {
        let to = skeleton_step(Pos::at('C', 4), Pos::at('C', 1), |_| true);
        assert_eq!(to, Some(Pos::at('C', 3)));
        let to = skeleton_step(Pos::at('E', 4), Pos::at('A', 3), |_| true);
        assert_eq!(to, Some(Pos::at('D', 4)));
    }

    #[test]
    fn enemies_are_named_as_in_the_prd() {
        assert_eq!(
            EnemyKind::Bat {
                flight: vec![Dir::Up]
            }
            .name(),
            "Bat"
        );
        assert_eq!(
            EnemyKind::Skeleton {
                phase: SkeletonPhase::StepFirst
            }
            .name(),
            "Skeleton"
        );
        assert_eq!(EnemyKind::GreenSlime.name(), "Green Slime");
    }
}
