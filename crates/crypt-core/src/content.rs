//! The demo's rooms (basement-encounters), as Rust data (content-as-rust-data).

use crate::enemy::EnemySpec;

/// The tempos the player can choose, in BPM (beat-and-timing FR-001).
pub const TEMPOS: [u32; 3] = [70, 80, 90];

/// The tempo until the player chooses another.
pub const DEFAULT_TEMPO: u32 = 80;

/// Seconds between beats at `bpm`.
pub fn beat_seconds(bpm: u32) -> f64 {
    60.0 / f64::from(bpm)
}

/// Beats in a bar (4/4, beat-and-timing FR-001).
pub const BEATS_PER_MEASURE: u32 = 4;

/// Bars in a round: two of preview, then two of execution (combat FR-003).
pub const PREVIEW_BARS: u32 = 2;
pub const EXECUTION_BARS: u32 = 2;

/// The player's maximum and starting HP (combat FR-002, demo FR-004).
pub const PLAYER_MAX_HP: u32 = 30;

/// The most enemies a room's row holds (combat FR-001).
pub const MAX_ENEMIES: usize = 3;

/// A hand-authored room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub name: &'static str,
    pub base_gold: u32,
    /// The row, left to right (combat FR-001).
    pub enemies: Vec<EnemySpec>,
}

/// basement-encounters FR-001.
pub fn room_1() -> Room {
    Room {
        name: "The Basement - Room 1",
        base_gold: 10,
        enemies: vec![
            EnemySpec::bat(0),
            EnemySpec::skeleton([4, 8]),
            EnemySpec::slime(0),
        ],
    }
}

/// basement-encounters FR-002.
pub fn room_2() -> Room {
    Room {
        name: "The Basement - Room 2",
        base_gold: 15,
        enemies: vec![EnemySpec::skeleton([2, 6]), EnemySpec::skeleton([4, 8])],
    }
}

/// The run: room 1, then room 2 (demo FR-003).
pub fn run_rooms() -> [Room; 2] {
    [room_1(), room_2()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enemy::{Enemy, EnemyId, EnemyKind, Move};

    /// The notes an enemy placed by `spec` writes in each of its first rounds.
    fn notes(spec: EnemySpec, rounds: usize) -> Vec<Vec<(u8, Move)>> {
        let mut e = Enemy::new(EnemyId(0), spec);
        (0..rounds)
            .map(|_| {
                let n = e.notes();
                e.next_round();
                n
            })
            .collect()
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
        assert_eq!(
            notes(r.enemies[0], 1),
            [vec![(2, Move::Swoop), (6, Move::Swoop)]]
        );
        assert_eq!(
            notes(r.enemies[1], 1),
            [vec![(4, Move::Strike), (8, Move::Strike)]]
        );
        assert_eq!(notes(r.enemies[2], 2), [vec![], vec![(7, Move::Splat)]]);
    }

    #[test]
    fn room_2_skeletons_strike_on_every_even_slot() {
        let r = room_2();
        assert_eq!(r.base_gold, 15);
        assert_eq!(
            notes(r.enemies[0], 1),
            [vec![(2, Move::Strike), (6, Move::Strike)]]
        );
        assert_eq!(
            notes(r.enemies[1], 1),
            [vec![(4, Move::Strike), (8, Move::Strike)]]
        );
    }

    #[test]
    fn a_round_is_two_preview_bars_then_two_execution_bars() {
        assert_eq!((PREVIEW_BARS, EXECUTION_BARS), (2, 2));
    }

    #[test]
    fn no_two_enemy_notes_share_a_slot_in_either_room() {
        for room in run_rooms() {
            let mut enemies: Vec<Enemy> = room
                .enemies
                .iter()
                .enumerate()
                .map(|(i, &s)| Enemy::new(EnemyId(i), s))
                .collect();
            for _ in 0..4 {
                let mut slots: Vec<u8> = enemies
                    .iter()
                    .flat_map(|e| e.notes().into_iter().map(|(s, _)| s))
                    .collect();
                let n = slots.len();
                slots.sort();
                slots.dedup();
                assert_eq!(slots.len(), n, "{}", room.name);
                enemies.iter_mut().for_each(Enemy::next_round);
            }
        }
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
