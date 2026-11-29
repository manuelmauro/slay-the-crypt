//! The Basement's enemies (basement-enemies).

use crate::content::BEATS_PER_MEASURE;

/// The kinds of enemy in the demo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    /// basement-enemies FR-001.
    Bat,
    /// basement-enemies FR-002.
    Skeleton,
    /// basement-enemies FR-003.
    GreenSlime,
    /// A test stand-in with plenty of HP that never does anything.
    #[cfg(test)]
    Dummy,
}

/// One step of an enemy's pattern, and so what its telegraph shows
/// (combat FR-015).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Fly,
    Swoop,
    Perch,
    Rattle,
    Raise,
    Strike,
    Idle,
    WindUp,
    Splat,
}

// basement-enemies FR-001..FR-003.
pub const BAT_HP: u32 = 4;
pub const BAT_DAMAGE: u32 = 2;
pub const SKELETON_HP: u32 = 8;
pub const SKELETON_DAMAGE: u32 = 5;
pub const SLIME_HP: u32 = 6;
pub const SPLAT_DAMAGE: u32 = 4;

const BAT_LOOP: [Intent; 4] = [Intent::Fly, Intent::Fly, Intent::Swoop, Intent::Perch];
const SKELETON_LOOP: [Intent; 4] = [
    Intent::Rattle,
    Intent::Rattle,
    Intent::Raise,
    Intent::Strike,
];
const SLIME_LOOP: [Intent; 4] = [Intent::Idle, Intent::Idle, Intent::WindUp, Intent::Splat];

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

    /// The looping pattern, one step per beat.
    pub fn pattern(self) -> &'static [Intent] {
        match self {
            EnemyKind::Bat => &BAT_LOOP,
            EnemyKind::Skeleton => &SKELETON_LOOP,
            EnemyKind::GreenSlime => &SLIME_LOOP,
            #[cfg(test)]
            EnemyKind::Dummy => &[Intent::Idle],
        }
    }

    /// Whether the pattern follows the measure instead of its own count
    /// (basement-enemies FR-003).
    pub fn tied_to_measure(self) -> bool {
        self == EnemyKind::GreenSlime
    }
}

impl Intent {
    /// The damage this step deals to the player, if any.
    pub fn damage(self) -> Option<u32> {
        match self {
            Intent::Swoop => Some(BAT_DAMAGE),
            Intent::Strike => Some(SKELETON_DAMAGE),
            Intent::Splat => Some(SPLAT_DAMAGE),
            _ => None,
        }
    }

    /// Whether a Bat taking this step is airborne afterwards
    /// (basement-enemies FR-001).
    fn leaves_airborne(self) -> Option<bool> {
        match self {
            Intent::Fly => Some(true),
            Intent::Swoop | Intent::Perch => Some(false),
            _ => None,
        }
    }
}

/// An enemy placed in a room: its kind and its phase, the index of the
/// pattern step it takes on beat 1 (basement-encounters). The phase of an
/// enemy tied to the measure is ignored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpec {
    pub kind: EnemyKind,
    pub phase: usize,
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
    /// Its phase plus the actions it has taken: the pattern step of its next
    /// action, before wrapping around the loop.
    step: usize,
    pub airborne: bool,
    pub staggered: bool,
}

/// What an enemy will do and when (combat FR-015).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Telegraph {
    pub enemy: EnemyId,
    /// What it does on the next beat; `None` when staggered.
    pub intent: Option<Intent>,
    /// Beats until its next damaging step, 1 meaning the next beat, and the
    /// damage that step deals.
    pub next_damage: Option<(u32, u32)>,
    pub airborne: bool,
    pub staggered: bool,
    /// Whether the next beat's action damages the player.
    pub warning: bool,
}

/// How far ahead a telegraph looks for the next damaging step: one whole
/// loop, plus one beat for a stagger.
const LOOKAHEAD: u32 = 5;

impl Enemy {
    pub fn new(id: EnemyId, spec: EnemySpec) -> Self {
        Enemy {
            id,
            kind: spec.kind,
            hp: spec.kind.max_hp(),
            step: spec.phase,
            airborne: spec.kind == EnemyKind::Bat,
            staggered: false,
        }
    }

    /// The step it takes `k` actions from now (0 = the next one), on room
    /// beat `beat + k`, ignoring any stagger.
    fn step_at(&self, beat: u32, k: u32) -> Intent {
        let pattern = self.kind.pattern();
        let index = if self.kind.tied_to_measure() {
            ((beat - 1 + k) % BEATS_PER_MEASURE) as usize
        } else {
            (self.step + k as usize) % pattern.len()
        };
        pattern[index]
    }

    /// Takes the action for room beat `beat` and returns the step taken, or
    /// `None` when staggered (drummer-starter-deck FR-002).
    pub fn act(&mut self, beat: u32) -> Option<Intent> {
        if std::mem::take(&mut self.staggered) {
            return None;
        }
        let intent = self.step_at(beat, 0);
        self.step += 1;
        if let Some(airborne) = intent.leaves_airborne() {
            self.airborne = airborne;
        }
        Some(intent)
    }

    /// The telegraph before room beat `beat` (combat FR-015).
    pub fn telegraph(&self, beat: u32) -> Telegraph {
        let intent = (!self.staggered).then(|| self.step_at(beat, 0));
        let skip = u32::from(self.staggered);
        let next_damage = (0..LOOKAHEAD).find_map(|k| {
            // A stagger delays a pattern of its own but not one tied to the
            // measure: either way, beat `beat + skip + k` is checked.
            let k_pattern = if self.kind.tied_to_measure() {
                skip + k
            } else {
                k
            };
            self.step_at(beat, k_pattern)
                .damage()
                .map(|d| (skip + k + 1, d))
        });
        Telegraph {
            enemy: self.id,
            intent,
            next_damage,
            airborne: self.airborne,
            staggered: self.staggered,
            warning: intent.and_then(Intent::damage).is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enemy(kind: EnemyKind, phase: usize) -> Enemy {
        Enemy::new(EnemyId(0), EnemySpec { kind, phase })
    }

    fn steps(e: &mut Enemy, beats: std::ops::RangeInclusive<u32>) -> Vec<Option<Intent>> {
        beats.map(|b| e.act(b)).collect()
    }

    #[test]
    fn the_bat_loops_and_is_airborne_after_flying() {
        use Intent::*;
        let mut bat = enemy(EnemyKind::Bat, 0);
        assert!(bat.airborne, "a Bat starts airborne");
        let mut seen = Vec::new();
        for b in 1..=5 {
            seen.push((bat.act(b), bat.airborne));
        }
        assert_eq!(
            seen,
            vec![
                (Some(Fly), true),
                (Some(Fly), true),
                (Some(Swoop), false),
                (Some(Perch), false),
                (Some(Fly), true),
            ]
        );
    }

    #[test]
    fn the_phase_picks_the_step_on_beat_one() {
        use Intent::*;
        let mut skeleton = enemy(EnemyKind::Skeleton, 3);
        assert_eq!(
            steps(&mut skeleton, 1..=5),
            vec![
                Some(Strike),
                Some(Rattle),
                Some(Rattle),
                Some(Raise),
                Some(Strike)
            ]
        );
    }

    #[test]
    fn the_slime_follows_the_measure_whatever_its_phase() {
        use Intent::*;
        let mut slime = enemy(EnemyKind::GreenSlime, 2);
        assert_eq!(
            steps(&mut slime, 3..=6),
            vec![Some(WindUp), Some(Splat), Some(Idle), Some(Idle)]
        );
    }

    #[test]
    fn a_stagger_delays_the_whole_pattern_by_a_beat() {
        use Intent::*;
        let mut skeleton = enemy(EnemyKind::Skeleton, 3);
        skeleton.staggered = true;
        assert_eq!(
            steps(&mut skeleton, 1..=3),
            vec![None, Some(Strike), Some(Rattle)]
        );
        assert!(!skeleton.staggered);
    }

    #[test]
    fn a_staggered_slime_skips_a_beat_but_keeps_to_the_measure() {
        use Intent::*;
        let mut slime = enemy(EnemyKind::GreenSlime, 0);
        slime.staggered = true;
        assert_eq!(steps(&mut slime, 3..=4), vec![None, Some(Splat)]);
    }

    #[test]
    fn a_staggered_bat_stays_airborne() {
        let mut bat = enemy(EnemyKind::Bat, 0);
        bat.staggered = true;
        assert_eq!(bat.act(1), None);
        assert!(bat.airborne);
    }

    #[test]
    fn telegraphs_count_the_beats_to_the_next_hit() {
        let skeleton = enemy(EnemyKind::Skeleton, 0);
        let t = skeleton.telegraph(1);
        assert_eq!(t.intent, Some(Intent::Rattle));
        assert_eq!(t.next_damage, Some((4, SKELETON_DAMAGE)));
        assert!(!t.warning);
        let striking = enemy(EnemyKind::Skeleton, 3).telegraph(1);
        assert_eq!(striking.next_damage, Some((1, SKELETON_DAMAGE)));
        assert!(striking.warning);
        let slime = enemy(EnemyKind::GreenSlime, 0).telegraph(2);
        assert_eq!(slime.next_damage, Some((3, SPLAT_DAMAGE)));
        assert_eq!(
            enemy(EnemyKind::Bat, 0).telegraph(1).next_damage,
            Some((3, 2))
        );
        assert_eq!(enemy(EnemyKind::Dummy, 0).telegraph(1).next_damage, None);
    }

    #[test]
    fn a_staggered_telegraph_shows_the_delay() {
        let mut skeleton = enemy(EnemyKind::Skeleton, 3);
        skeleton.staggered = true;
        let t = skeleton.telegraph(1);
        assert_eq!(t.intent, None);
        assert!(t.staggered && !t.warning);
        assert_eq!(t.next_damage, Some((2, SKELETON_DAMAGE)));
        // The Slime's SPLAT stays on beat 4 even when staggered on beat 3.
        let mut slime = enemy(EnemyKind::GreenSlime, 0);
        slime.staggered = true;
        assert_eq!(slime.telegraph(3).next_damage, Some((2, SPLAT_DAMAGE)));
        // Staggered on beat 4 itself, it misses that SPLAT and waits a measure.
        assert_eq!(slime.telegraph(4).next_damage, Some((5, SPLAT_DAMAGE)));
    }

    #[test]
    fn only_attacks_deal_damage() {
        use Intent::*;
        let damaging: Vec<_> = [
            Fly, Swoop, Perch, Rattle, Raise, Strike, Idle, WindUp, Splat,
        ]
        .into_iter()
        .filter_map(|i| i.damage().map(|d| (i, d)))
        .collect();
        assert_eq!(damaging, vec![(Swoop, 2), (Strike, 5), (Splat, 4)]);
    }

    #[test]
    fn enemies_are_named_as_in_the_prd() {
        assert_eq!(EnemyKind::Bat.name(), "Bat");
        assert_eq!(EnemyKind::Skeleton.name(), "Skeleton");
        assert_eq!(EnemyKind::GreenSlime.name(), "Green Slime");
        assert_eq!(EnemyKind::Bat.max_hp(), 4);
        assert_eq!(EnemyKind::Skeleton.max_hp(), 8);
        assert_eq!(EnemyKind::GreenSlime.max_hp(), 6);
    }
}
