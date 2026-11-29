//! The demo's rooms (basement-encounters), as Rust data (content-as-rust-data).

use crate::enemy::{EnemyKind, EnemySpec, SkeletonPhase};
use crate::grid::{Dir, Pos};

/// The demo song's tempo (beat-and-timing FR-001).
pub const BPM: f64 = 90.0;

/// Seconds between beats.
pub const BEAT_SECONDS: f64 = 60.0 / BPM;

/// Beats in a measure (4/4, beat-and-timing FR-001).
pub const BEATS_PER_MEASURE: u32 = 4;

/// The player's maximum and starting HP (combat FR-002, demo FR-004).
pub const PLAYER_MAX_HP: u32 = 30;

/// A hand-authored room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub name: &'static str,
    pub base_gold: u32,
    pub player_start: Pos,
    /// In the order they act (combat FR-006).
    pub enemies: Vec<EnemySpec>,
}

/// basement-encounters FR-001.
pub fn room_1() -> Room {
    Room {
        name: "The Basement - Room 1",
        base_gold: 10,
        player_start: Pos::at('C', 5),
        enemies: vec![
            EnemySpec {
                kind: EnemyKind::Bat {
                    flight: vec![Dir::Down, Dir::Left, Dir::Up, Dir::Right],
                },
                at: Pos::at('C', 3),
            },
            EnemySpec {
                kind: EnemyKind::Skeleton {
                    phase: SkeletonPhase::StepFirst,
                },
                at: Pos::at('D', 1),
            },
            EnemySpec {
                kind: EnemyKind::GreenSlime,
                at: Pos::at('B', 3),
            },
        ],
    }
}

/// basement-encounters FR-002.
pub fn room_2() -> Room {
    Room {
        name: "The Basement - Room 2",
        base_gold: 15,
        player_start: Pos::at('C', 5),
        enemies: vec![
            EnemySpec {
                kind: EnemyKind::Skeleton {
                    phase: SkeletonPhase::StepFirst,
                },
                at: Pos::at('B', 1),
            },
            EnemySpec {
                kind: EnemyKind::Skeleton {
                    phase: SkeletonPhase::PauseFirst,
                },
                at: Pos::at('D', 1),
            },
        ],
    }
}

/// The run: room 1, then room 2 (demo FR-003).
pub fn run_rooms() -> [Room; 2] {
    [room_1(), room_2()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn rooms_put_every_unit_on_its_own_tile() {
        for room in run_rooms() {
            let mut tiles: HashSet<Pos> = room.enemies.iter().map(|e| e.at).collect();
            assert_eq!(tiles.len(), room.enemies.len(), "{}", room.name);
            assert!(tiles.insert(room.player_start), "{}", room.name);
        }
    }

    #[test]
    fn bats_have_a_flight() {
        for room in run_rooms() {
            for e in &room.enemies {
                if let EnemyKind::Bat { flight } = &e.kind {
                    assert!(!flight.is_empty());
                }
            }
        }
    }

    #[test]
    fn ninety_bpm_is_two_thirds_of_a_second() {
        assert!((BEAT_SECONDS - 0.666_666).abs() < 1e-5);
    }
}
