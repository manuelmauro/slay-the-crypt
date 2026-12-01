//! The demo's rooms (basement-encounters), as Rust data (content-as-rust-data).

use crate::enemy::EnemySpec;

/// The tempos the player can choose, in BPM (beat-and-timing FR-001).
pub const TEMPOS: [u32; 3] = [70, 80, 90];

/// The tempo until the player chooses another.
pub const DEFAULT_TEMPO: u32 = 80;

/// BPM added each room: the chosen tempo is room 1's (demo FR-003).
pub const TEMPO_STEP: u32 = 10;

/// Every tempo a run can reach: the chosen tempos and each later room's.
pub const SONG_TEMPOS: [u32; 6] = [70, 80, 90, 100, 110, 120];

/// The tempo of room `room` (0-based) for a run started at `start` BPM.
pub fn room_tempo(start: u32, room: usize) -> u32 {
    start + TEMPO_STEP * room as u32
}

/// Seconds between beats at `bpm`.
pub fn beat_seconds(bpm: u32) -> f64 {
    60.0 / f64::from(bpm)
}

/// Beats in a measure (4/4, beat-and-timing FR-001).
pub const BEATS_PER_MEASURE: u32 = 4;

/// Beats each staff slot lasts: one quarter note per slot, so the 8-slot
/// staff spans two measures (beat-and-timing FR-002).
pub const BEATS_PER_SLOT: u32 = 1;

/// Beats the performed staff lasts, from slot 1 to its end.
pub const STAFF_BEATS: u32 = crate::combat::SLOTS as u32 * BEATS_PER_SLOT;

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
            EnemySpec::bat(0),
            EnemySpec::skeleton(5),
            EnemySpec::slime(0),
        ],
    }
}

/// basement-encounters FR-002.
pub fn room_2() -> Room {
    Room {
        name: "The Basement - Room 2",
        base_gold: 15,
        enemies: vec![EnemySpec::skeleton(3), EnemySpec::wisp()],
    }
}

/// basement-encounters FR-005.
pub fn room_3() -> Room {
    Room {
        name: "The Basement - Room 3",
        base_gold: 20,
        enemies: vec![
            EnemySpec::skeleton(1),
            EnemySpec::bat(1),
            EnemySpec::slime(1),
        ],
    }
}

/// basement-encounters FR-006.
pub fn boss_room() -> Room {
    Room {
        name: "The Basement - The Bone Drummer",
        base_gold: 30,
        enemies: vec![EnemySpec::bone_drummer()],
    }
}

/// The run: rooms 1 to 3, then the boss (demo FR-003).
pub fn run_rooms() -> [Room; 4] {
    [room_1(), room_2(), room_3(), boss_room()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enemy::{Enemy, EnemyId, EnemyKind, Move};

    /// The notes an enemy placed by `spec` writes on each of its first turns.
    fn notes(spec: EnemySpec, turns: usize) -> Vec<Vec<(u8, Move)>> {
        let mut e = Enemy::new(EnemyId(0), spec);
        (0..turns)
            .map(|_| {
                let n = e.notes();
                e.next_turn();
                n
            })
            .collect()
    }

    #[test]
    fn each_room_is_ten_bpm_faster_and_every_tempo_has_a_song() {
        assert_eq!(
            (0..4).map(|r| room_tempo(80, r)).collect::<Vec<_>>(),
            [80, 90, 100, 110]
        );
        for start in TEMPOS {
            for room in 0..run_rooms().len() {
                assert!(SONG_TEMPOS.contains(&room_tempo(start, room)));
            }
        }
    }

    #[test]
    fn the_default_tempo_is_80_bpm_with_beats_750_ms_apart() {
        assert_eq!(DEFAULT_TEMPO, 80);
        assert!(TEMPOS.contains(&DEFAULT_TEMPO));
        assert!((beat_seconds(DEFAULT_TEMPO) - 0.75).abs() < 1e-12);
        assert!((beat_seconds(90) - 2.0 / 3.0).abs() < 1e-12);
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
        assert_eq!(notes(r.enemies[0], 1), [vec![(3, Move::Swoop)]]);
        assert_eq!(notes(r.enemies[1], 1), [vec![(5, Move::Strike)]]);
        assert_eq!(notes(r.enemies[2], 2), [vec![], vec![(7, Move::Splat)]]);
    }

    #[test]
    fn room_2_is_a_skeleton_and_an_echo_wisp() {
        let r = room_2();
        assert_eq!(r.base_gold, 15);
        assert_eq!(notes(r.enemies[0], 1), [vec![(3, Move::Strike)]]);
        assert_eq!(r.enemies[1].kind, EnemyKind::EchoWisp);
    }

    #[test]
    fn rooms_fit_the_row() {
        for room in run_rooms() {
            assert!(!room.enemies.is_empty() && room.enemies.len() <= MAX_ENEMIES);
        }
    }

    #[test]
    fn room_3_brings_back_all_three_with_their_plans_together() {
        let r = room_3();
        assert_eq!(r.base_gold, 20);
        assert_eq!(
            notes(r.enemies[0], 2),
            [[(1, Move::Strike)], [(1, Move::Strike)]]
        );
        assert_eq!(notes(r.enemies[1], 1), [vec![(6, Move::Swoop)]]);
        assert_eq!(notes(r.enemies[2], 2), [vec![(7, Move::Splat)], vec![]]);
    }

    #[test]
    fn the_boss_room_is_the_bone_drummer_alone() {
        let r = boss_room();
        assert_eq!(r.base_gold, 30);
        let kinds: Vec<_> = r.enemies.iter().map(|e| e.kind).collect();
        assert_eq!(kinds, [EnemyKind::BoneDrummer]);
        assert_eq!(
            notes(r.enemies[0], 1),
            [vec![(1, Move::Call), (3, Move::Call)]]
        );
    }

    #[test]
    fn the_run_is_three_rooms_then_the_boss() {
        let rooms = run_rooms();
        assert_eq!(rooms, [room_1(), room_2(), room_3(), boss_room()]);
        let names: std::collections::HashSet<_> = rooms.iter().map(|r| r.name).collect();
        assert_eq!(names.len(), 4);
    }
}
