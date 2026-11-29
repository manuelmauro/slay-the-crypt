//! The demo's rooms (basement-encounters), as Rust data (content-as-rust-data).

use crate::enemy::{EnemyKind, EnemySpec};

/// The demo song's tempo (beat-and-timing FR-001).
pub const BPM: f64 = 90.0;

/// Seconds between beats.
pub const BEAT_SECONDS: f64 = 60.0 / BPM;

/// Beats in a measure (4/4, beat-and-timing FR-001).
pub const BEATS_PER_MEASURE: u32 = 4;

/// The player's maximum and starting HP (combat FR-002, demo FR-004).
pub const PLAYER_MAX_HP: u32 = 30;

/// The most enemies a room's row holds (combat FR-001).
pub const MAX_ENEMIES: usize = 3;

/// A hand-authored room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub name: &'static str,
    pub base_gold: u32,
    /// The row, left to right, which is also the order they act in
    /// (combat FR-001, FR-006).
    pub enemies: Vec<EnemySpec>,
}

/// basement-encounters FR-001.
pub fn room_1() -> Room {
    Room {
        name: "The Basement - Room 1",
        base_gold: 10,
        enemies: vec![
            // The first Fly.
            EnemySpec {
                kind: EnemyKind::Bat,
                phase: 0,
            },
            // Strike.
            EnemySpec {
                kind: EnemyKind::Skeleton,
                phase: 3,
            },
            EnemySpec {
                kind: EnemyKind::GreenSlime,
                phase: 0,
            },
        ],
    }
}

/// basement-encounters FR-002.
pub fn room_2() -> Room {
    Room {
        name: "The Basement - Room 2",
        base_gold: 15,
        enemies: vec![
            // The first Rattle: strikes on beats 4, 8, 12...
            EnemySpec {
                kind: EnemyKind::Skeleton,
                phase: 0,
            },
            // Raise: strikes on beats 2, 6, 10...
            EnemySpec {
                kind: EnemyKind::Skeleton,
                phase: 2,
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
    use crate::enemy::{Enemy, EnemyId, Intent};

    /// The beats on which an enemy placed by `spec` deals damage, up to beat 12.
    fn hits(spec: EnemySpec) -> Vec<u32> {
        let mut e = Enemy::new(EnemyId(0), spec);
        (1..=12)
            .filter(|&b| e.act(b).and_then(Intent::damage).is_some())
            .collect()
    }

    #[test]
    fn beats_are_two_thirds_of_a_second_apart() {
        assert!((BEAT_SECONDS - 2.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn room_1_matches_the_prd() {
        let r = room_1();
        assert_eq!(r.base_gold, 10);
        let kinds: Vec<_> = r.enemies.iter().map(|e| e.kind).collect();
        assert_eq!(
            kinds,
            [EnemyKind::Bat, EnemyKind::Skeleton, EnemyKind::GreenSlime]
        );
        assert_eq!(hits(r.enemies[0]), [3, 7, 11], "Bat swoops");
        assert_eq!(hits(r.enemies[1]), [1, 5, 9], "Skeleton strikes");
        assert_eq!(hits(r.enemies[2]), [4, 8, 12], "Slime splats");
    }

    #[test]
    fn room_2_skeletons_alternate_every_two_beats() {
        let r = room_2();
        assert_eq!(r.base_gold, 15);
        assert!(r.enemies.iter().all(|e| e.kind == EnemyKind::Skeleton));
        assert_eq!(hits(r.enemies[0]), [4, 8, 12]);
        assert_eq!(hits(r.enemies[1]), [2, 6, 10]);
    }

    #[test]
    fn rooms_fit_the_row() {
        for room in run_rooms() {
            assert!(!room.enemies.is_empty() && room.enemies.len() <= MAX_ENEMIES);
        }
    }

    #[test]
    fn the_run_is_room_1_then_room_2() {
        let [a, b] = run_rooms();
        assert_eq!(a, room_1());
        assert_eq!(b, room_2());
        assert_ne!(a.name, b.name);
    }
}
