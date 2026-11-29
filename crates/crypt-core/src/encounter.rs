//! A room played against the beat: count-in, judging, and resolving each
//! beat exactly once (beat-and-timing FR-002..FR-009, combat FR-014).

use crate::combat::{Action, BeatInput, Combat, CombatEvent, Side};
use crate::content::BEATS_PER_MEASURE;
use crate::timing::{self, EPSILON, WINDOW};

/// A key event, already mapped from the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Left or Right, choosing the target (combat FR-005).
    Target(Side),
    /// A slot key or Space going down (beat-and-timing FR-005).
    Press(Action),
    /// A slot key coming up, 0-based.
    Release(usize),
}

/// Something that happened while updating the room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Beat {
        beat: u32,
        input: BeatInput,
        events: Vec<CombatEvent>,
    },
    /// A charge lost between beats (combat FR-014).
    Between { events: Vec<CombatEvent> },
}

/// A room in progress, scheduled on the song's beat grid. Song beat `g`
/// falls at `g × beat_seconds`; song beat 0 is a downbeat.
#[derive(Clone, Debug)]
pub struct Encounter {
    combat: Combat,
    beat_seconds: f64,
    /// Room beat `n` is song beat `offset + n`. Always 3 modulo 4, so room
    /// downbeats are song downbeats.
    offset: i64,
    /// The next room beat to resolve.
    next: u32,
    /// Song time at which the current count-in ends: action inputs before it
    /// are ignored (beat-and-timing FR-003).
    count_in_end: f64,
}

impl Encounter {
    /// Starts a room at song time `now`. Its count-in is the first whole
    /// measure of the song that starts at or after `now` (demo FR-005).
    pub fn start(combat: Combat, beat_seconds: f64, now: f64) -> Self {
        let first = (now / beat_seconds - EPSILON).ceil() as i64;
        let measure = i64::from(BEATS_PER_MEASURE);
        let count_in = first.div_euclid(measure) * measure
            + if first.rem_euclid(measure) == 0 {
                0
            } else {
                measure
            };
        let mut encounter = Encounter {
            combat,
            beat_seconds,
            offset: count_in + measure - 1,
            next: 1,
            count_in_end: 0.0,
        };
        encounter.count_in_end = encounter.beat_time(1) - WINDOW;
        encounter
    }

    pub fn combat(&self) -> &Combat {
        &self.combat
    }

    /// The next room beat to resolve.
    pub fn next_beat(&self) -> u32 {
        self.next
    }

    /// Song time of room beat `n`.
    pub fn beat_time(&self, n: u32) -> f64 {
        self.song_beat_time(self.offset + i64::from(n))
    }

    fn song_beat_time(&self, g: i64) -> f64 {
        g as f64 * self.beat_seconds
    }

    /// The first song beat of the count-in before the next room beat.
    fn count_in_start(&self) -> i64 {
        self.offset + i64::from(self.next) - i64::from(BEATS_PER_MEASURE)
    }

    /// Whether `now` is during, or waiting for, a count-in: from the room's
    /// start or a resume until the window of the beat after the count-in
    /// opens. Action inputs are ignored then (beat-and-timing FR-003).
    pub fn in_count_in(&self, now: f64) -> bool {
        now < self.count_in_end - EPSILON
    }

    /// The count shown at `now`: 4, 3, 2, 1 on the count-in's beats
    /// (beat-and-timing FR-003), or `None` outside it.
    pub fn count_in_number(&self, now: f64) -> Option<u8> {
        if !self.in_count_in(now) {
            return None;
        }
        let start = self.count_in_start();
        let beat = (now / self.beat_seconds + EPSILON).floor() as i64;
        let k = beat - start;
        (0..i64::from(BEATS_PER_MEASURE))
            .contains(&k)
            .then(|| (i64::from(BEATS_PER_MEASURE) - k) as u8)
    }

    /// Handles everything up to song time `now`: beats whose windows have
    /// closed, then the keys received this frame, all at `now`
    /// (judge-input-at-frame-time).
    pub fn update(&mut self, now: f64, keys: &[Key]) -> Vec<Step> {
        let mut steps = Vec::new();
        self.resolve_due(now, &mut steps);
        for &key in keys {
            if self.combat.outcome().is_some() {
                break;
            }
            match key {
                Key::Target(side) => self.combat.retarget(side),
                Key::Press(action) => {
                    if self.combat.charge().is_none() && !self.in_count_in(now) {
                        self.press(now, action, &mut steps);
                    }
                }
                Key::Release(slot) => {
                    if self.combat.charge().is_some_and(|c| c.slot == slot) {
                        self.release(now, &mut steps);
                    }
                }
            }
        }
        steps
    }

    /// Resumes after a pause at song time `now` (demo FR-008). The next beat
    /// moves by whole measures until a full count-in fits before it.
    /// A charge survives only if its key is still held.
    pub fn resume(&mut self, now: f64, held: impl Fn(usize) -> bool) -> Vec<Step> {
        let mut steps = Vec::new();
        if self.combat.charge().is_some_and(|c| !held(c.slot)) {
            steps.push(Step::Between {
                events: self.combat.abandon_charge(),
            });
        }
        while self.song_beat_time(self.count_in_start()) < now - EPSILON {
            self.offset += i64::from(BEATS_PER_MEASURE);
        }
        self.count_in_end = self.beat_time(self.next) - WINDOW;
        steps
    }

    /// Resolves beats whose time has come without an input: the middle beat
    /// of a charge, and beats whose window has closed (beat-and-timing FR-009).
    fn resolve_due(&mut self, now: f64, steps: &mut Vec<Step>) {
        while self.combat.outcome().is_none() {
            let t = self.beat_time(self.next);
            let holding = self
                .combat
                .charge()
                .is_some_and(|c| self.next == c.start + 1);
            if holding && now >= t {
                self.resolve(BeatInput::Hold, steps);
            } else if now > t + WINDOW + EPSILON {
                self.resolve(BeatInput::Miss, steps);
            } else {
                break;
            }
        }
    }

    /// beat-and-timing FR-006..FR-008.
    fn press(&mut self, now: f64, action: Action, steps: &mut Vec<Step>) {
        let t = self.beat_time(self.next);
        if let Some(grade) = timing::grade(now - t) {
            self.resolve(BeatInput::Act { action, grade }, steps);
        } else if self.nearest_is_next(now) {
            self.resolve(BeatInput::Miss, steps);
        }
    }

    /// combat FR-014: a release on the third beat's window plays the card;
    /// any other release loses it, and the beat it falls on is a Miss.
    fn release(&mut self, now: f64, steps: &mut Vec<Step>) {
        let Some(charge) = self.combat.charge() else {
            return;
        };
        let t = self.beat_time(self.next);
        if self.next == charge.start + 2
            && let Some(grade) = timing::grade(now - t)
        {
            self.resolve(
                BeatInput::Act {
                    action: Action::Release,
                    grade,
                },
                steps,
            );
            return;
        }
        steps.push(Step::Between {
            events: self.combat.abandon_charge(),
        });
        // Inside the next beat's window, the next beat is always the nearest:
        // beats are further apart than two windows.
        if self.nearest_is_next(now) {
            self.resolve(BeatInput::Miss, steps);
        }
    }

    /// Whether the next beat is at least as near to `now` as the last one
    /// resolved (beat-and-timing FR-008).
    fn nearest_is_next(&self, now: f64) -> bool {
        let next = self.beat_time(self.next);
        let previous = self.beat_time(self.next - 1);
        next - now <= now - previous
    }

    fn resolve(&mut self, input: BeatInput, steps: &mut Vec<Step>) {
        let beat = self.next;
        let events = self.combat.resolve_beat(input);
        self.next += 1;
        steps.push(Step::Beat {
            beat,
            input,
            events,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card::{self, *};
    use crate::combat::Grade;
    use crate::content::Room;
    use crate::enemy::{EnemyId, EnemyKind, EnemySpec};

    const BEAT: f64 = 0.5;

    fn quiet_room() -> Room {
        let dummy = EnemySpec {
            kind: EnemyKind::Dummy,
            phase: 0,
        };
        Room {
            name: "test",
            base_gold: 10,
            enemies: vec![dummy, dummy],
        }
    }

    fn encounter(order: &[Card], now: f64) -> Encounter {
        let combat = Combat::with_draw_order(&quiet_room(), order.to_vec(), 30);
        Encounter::start(combat, BEAT, now)
    }

    fn beats(steps: &[Step]) -> Vec<(u32, BeatInput)> {
        steps
            .iter()
            .filter_map(|s| match s {
                Step::Beat { beat, input, .. } => Some((*beat, *input)),
                Step::Between { .. } => None,
            })
            .collect()
    }

    const SPACE: Key = Key::Press(Action::Space);

    fn act(grade: Grade) -> BeatInput {
        BeatInput::Act {
            action: Action::Space,
            grade,
        }
    }

    #[test]
    fn the_first_room_counts_in_from_the_start_of_the_song() {
        let e = encounter(&[GuardRoll; 4], 0.0);
        // Count-in on song beats 0..3, room beat 1 on song beat 4.
        assert_eq!(e.beat_time(1), 4.0 * BEAT);
        assert_eq!(e.count_in_number(0.0), Some(4));
        assert_eq!(e.count_in_number(3.0 * BEAT + 0.1), Some(1));
        assert_eq!(e.count_in_number(4.0 * BEAT), None);
    }

    #[test]
    fn a_later_room_waits_for_the_next_downbeat() {
        // Song beat 9 has passed; the next downbeat is song beat 12.
        let e = encounter(&[GuardRoll; 4], 9.2 * BEAT);
        assert_eq!(e.beat_time(1), 16.0 * BEAT);
        assert_eq!(e.count_in_number(10.0 * BEAT), None);
        assert_eq!(e.count_in_number(12.0 * BEAT), Some(4));
        // Exactly on a downbeat, that downbeat starts the count-in.
        let e = encounter(&[GuardRoll; 4], 8.0 * BEAT);
        assert_eq!(e.beat_time(1), 12.0 * BEAT);
    }

    #[test]
    fn no_count_is_shown_once_the_room_is_under_way() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        e.update(4.0 * BEAT, &[SPACE]);
        e.update(5.0 * BEAT, &[SPACE]);
        for t in [4.5, 5.2, 5.5, 5.9] {
            assert_eq!(e.count_in_number(t * BEAT), None, "at beat {t}");
        }
    }

    #[test]
    fn presses_during_the_count_in_are_ignored_not_misses() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let steps = e.update(1.0 * BEAT, &[SPACE]);
        assert!(steps.is_empty());
        // Still in the count-in 101 ms before beat 1.
        let steps = e.update(4.0 * BEAT - 0.101, &[SPACE]);
        assert!(steps.is_empty());
        // Inside the window: judged.
        let steps = e.update(4.0 * BEAT - 0.1, &[SPACE]);
        assert_eq!(beats(&steps), vec![(1, act(Grade::Good))]);
    }

    #[test]
    fn a_beat_with_no_input_misses_when_its_window_closes() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        assert!(e.update(t1 + 0.1, &[]).is_empty());
        let steps = e.update(t1 + 0.101, &[]);
        assert_eq!(beats(&steps), vec![(1, BeatInput::Miss)]);
    }

    #[test]
    fn several_closed_windows_resolve_in_order() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t3 = e.beat_time(3);
        let steps = e.update(t3 + 0.2, &[]);
        assert_eq!(
            beats(&steps),
            vec![
                (1, BeatInput::Miss),
                (2, BeatInput::Miss),
                (3, BeatInput::Miss)
            ]
        );
    }

    #[test]
    fn a_second_press_in_a_used_window_is_ignored() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        e.update(t1, &[SPACE]);
        let steps = e.update(t1 + 0.05, &[SPACE]);
        assert!(steps.is_empty());
        assert_eq!(e.next_beat(), 2);
    }

    #[test]
    fn an_early_press_outside_the_window_misses_the_next_beat() {
        // Wrong-answer: early presses ignored, so spamming is free.
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        e.update(t1, &[SPACE]);
        let t2 = e.beat_time(2);
        let steps = e.update(t2 - 0.15, &[SPACE]);
        assert_eq!(beats(&steps), vec![(2, BeatInput::Miss)]);
        // And beat 2 takes no further input.
        let steps = e.update(t2, &[SPACE]);
        assert!(steps.is_empty());
    }

    #[test]
    fn a_late_press_nearer_the_resolved_beat_is_ignored() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        e.update(t1, &[SPACE]);
        let steps = e.update(t1 + 0.15, &[SPACE]);
        assert!(steps.is_empty());
        assert_eq!(e.next_beat(), 2);
    }

    #[test]
    fn targeting_works_during_the_count_in() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        e.update(0.1, &[Key::Target(Side::Right)]);
        assert_eq!(e.combat().target(), Some(EnemyId(1)));
    }

    #[test]
    fn targeting_works_during_a_charge() {
        let mut e = charging();
        e.update(e.beat_time(1) + 0.3, &[Key::Target(Side::Right)]);
        assert_eq!(e.combat().target(), Some(EnemyId(1)));
        assert!(e.combat().charge().is_some());
    }

    fn charging() -> Encounter {
        let mut e = encounter(
            &[SnareRoll, GuardRoll, GuardRoll, GuardRoll, GuardRoll],
            0.0,
        );
        let t1 = e.beat_time(1);
        e.update(t1, &[Key::Press(Action::Slot(0))]);
        assert!(e.combat().charge().is_some());
        e
    }

    #[test]
    fn the_middle_beat_of_a_charge_resolves_on_the_beat_as_a_hold() {
        let mut e = charging();
        let t2 = e.beat_time(2);
        assert!(e.update(t2 - 0.01, &[]).is_empty());
        let steps = e.update(t2, &[]);
        assert_eq!(beats(&steps), vec![(2, BeatInput::Hold)]);
    }

    #[test]
    fn releasing_on_the_third_beat_plays_the_charge() {
        let mut e = charging();
        let t3 = e.beat_time(3);
        let steps = e.update(t3 + 0.02, &[Key::Release(0)]);
        assert_eq!(
            beats(&steps),
            vec![
                (2, BeatInput::Hold),
                (
                    3,
                    BeatInput::Act {
                        action: Action::Release,
                        grade: Grade::Perfect
                    }
                )
            ]
        );
    }

    #[test]
    fn other_presses_during_a_charge_are_ignored() {
        let mut e = charging();
        let t2 = e.beat_time(2);
        let steps = e.update(t2 - 0.02, &[SPACE, Key::Press(Action::Slot(1))]);
        assert!(steps.is_empty());
        assert!(e.combat().charge().is_some());
    }

    #[test]
    fn releasing_early_loses_the_charge_and_misses_the_beat_it_falls_on() {
        let mut e = charging();
        let t2 = e.beat_time(2);
        let steps = e.update(t2 - 0.05, &[Key::Release(0)]);
        assert!(matches!(steps[0], Step::Between { .. }));
        assert_eq!(beats(&steps), vec![(2, BeatInput::Miss)]);
        assert!(e.combat().charge().is_none());
    }

    #[test]
    fn releasing_a_different_key_does_nothing() {
        let mut e = charging();
        let t2 = e.beat_time(2);
        assert!(e.update(t2 - 0.05, &[Key::Release(1)]).is_empty());
        assert!(e.combat().charge().is_some());
    }

    #[test]
    fn holding_past_the_third_window_misses_and_loses_the_charge() {
        let mut e = charging();
        let t3 = e.beat_time(3);
        let steps = e.update(t3 + 0.2, &[]);
        assert_eq!(
            beats(&steps),
            vec![(2, BeatInput::Hold), (3, BeatInput::Miss)]
        );
        assert!(e.combat().charge().is_none());
    }

    #[test]
    fn resuming_inserts_a_count_in_of_whole_measures() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        e.update(t1, &[SPACE]);
        let old_t2 = e.beat_time(2);
        // Paused just after beat 1, resumed at the same song time.
        e.resume(t1 + 0.2, |_| false);
        let t2 = e.beat_time(2);
        assert_eq!(t2, old_t2 + 4.0 * BEAT);
        assert!(e.in_count_in(t1 + 0.3));
        assert_eq!(e.count_in_number(old_t2), Some(4));
        // Paused just after a beat's time but before its window closed:
        // the count-in moves on a further measure to stay whole.
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        e.resume(t1 + 0.05, |_| false);
        assert_eq!(e.beat_time(1), t1 + 8.0 * BEAT);
    }

    #[test]
    fn resuming_without_the_key_held_loses_the_charge() {
        let mut e = charging();
        let steps = e.resume(e.beat_time(1) + 0.2, |_| false);
        assert!(matches!(steps[0], Step::Between { .. }));
        assert!(e.combat().charge().is_none());
        let mut e = charging();
        assert!(e.resume(e.beat_time(1) + 0.2, |s| s == 0).is_empty());
        assert!(e.combat().charge().is_some());
    }

    #[test]
    fn presses_at_frame_times_grade_perfect_at_120_fps() {
        // judge-input-at-frame-time: a press made exactly on the beat is
        // seen on the next frame. At 120 fps that is at most 8.3 ms late.
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let frame = 1.0 / 120.0;
        let mut perfect = 0;
        for n in 1..=40 {
            let t = e.beat_time(n);
            let seen = ((t / frame).floor() + 1.0) * frame;
            for step in e.update(seen, &[SPACE]) {
                if let Step::Beat {
                    input:
                        BeatInput::Act {
                            grade: Grade::Perfect,
                            ..
                        },
                    ..
                } = step
                {
                    perfect += 1;
                }
            }
        }
        assert_eq!(perfect, 40);
    }

    #[test]
    fn after_resuming_the_count_in_ignores_presses_until_the_next_window() {
        let mut e = encounter(&[GuardRoll; 4], 0.0);
        let t1 = e.beat_time(1);
        e.update(t1, &[SPACE]);
        e.resume(t1 + 0.2, |_| false);
        let t2 = e.beat_time(2);
        assert!(e.update(t2 - 0.15, &[SPACE]).is_empty());
        let steps = e.update(t2 - 0.05, &[SPACE]);
        assert_eq!(beats(&steps), vec![(2, act(Grade::Good))]);
    }

    #[test]
    fn resuming_long_before_a_pending_count_in_keeps_it() {
        // Room 2 waiting for its downbeat: the count-in is still ahead.
        let mut e = encounter(&[GuardRoll; 4], 9.2 * BEAT);
        let t1 = e.beat_time(1);
        e.resume(9.5 * BEAT, |_| false);
        assert_eq!(e.beat_time(1), t1);
    }
}
