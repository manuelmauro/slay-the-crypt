//! A room played against the music: rounds of four bars on the song's beat
//! grid, two of preview and two of execution, in which every slot is played
//! exactly once (beat-and-timing FR-002..FR-009, combat FR-003, FR-008,
//! FR-009).

use crate::combat::{Combat, CombatEvent, FireError, Judgement, SLOTS};
use crate::content::{BEATS_PER_MEASURE, EXECUTION_BARS, PREVIEW_BARS};
use crate::timing::{self, EPSILON, WINDOW};

/// Beats from the start of a round to slot 1 (beat-and-timing FR-002).
pub const PREVIEW_BEATS: i64 = (PREVIEW_BARS * BEATS_PER_MEASURE) as i64;
/// Beats in a whole round.
pub const ROUND_BEATS: i64 = ((PREVIEW_BARS + EXECUTION_BARS) * BEATS_PER_MEASURE) as i64;

/// A judged key of the execution (beat-and-timing FR-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// D, F, J or K: the card in that hand place, 0 to 3.
    Card(usize),
    /// Space.
    Parry,
}

/// Something that happened while updating the room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The preview's playhead reached `slot` (combat FR-008).
    Revealed { slot: u8 },
    /// A slot of the execution was played or passed. `judgement` is `None`
    /// for a rest and for an unparryable note that landed.
    Slot {
        slot: u8,
        judgement: Option<Judgement>,
        events: Vec<CombatEvent>,
    },
    /// The execution ended and the next round began (combat FR-013).
    RoundEnd { events: Vec<CombatEvent> },
}

/// Where a song time falls in the current round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub preview: bool,
    /// The bar of its half, 1 or 2.
    pub bar: u8,
    /// The beat of that bar, 1 to 4.
    pub beat: u8,
}

/// A room in progress, scheduled on the song's beat grid. Song beat `g`
/// falls at `g × beat_seconds`; song beat 0 starts a bar.
#[derive(Clone, Debug)]
pub struct Encounter {
    combat: Combat,
    beat_seconds: f64,
    /// The song beat the current round starts on; always the start of a bar.
    round_start: i64,
    /// Slots the preview has revealed so far this round.
    revealed: u8,
    /// The first slot of the execution not yet played or passed.
    next: u8,
}

impl Encounter {
    /// Starts a room at song time `now`: its first round starts on the next
    /// bar (beat-and-timing FR-003).
    pub fn start(combat: Combat, beat_seconds: f64, now: f64) -> Self {
        let mut e = Encounter {
            combat,
            beat_seconds,
            round_start: 0,
            revealed: 0,
            next: 1,
        };
        e.round_start = e.next_bar(now);
        e
    }

    pub fn combat(&self) -> &Combat {
        &self.combat
    }

    /// The fight, for what can change at any time: the focus (combat FR-010).
    pub fn combat_mut(&mut self) -> &mut Combat {
        &mut self.combat
    }

    pub fn is_over(&self) -> bool {
        self.combat.outcome().is_some()
    }

    /// The first song beat on or after `now` that starts a bar.
    fn next_bar(&self, now: f64) -> i64 {
        let first = (now / self.beat_seconds - EPSILON).ceil() as i64;
        let m = i64::from(BEATS_PER_MEASURE);
        (first + m - 1).div_euclid(m) * m
    }

    fn beat_time(&self, beat: i64) -> f64 {
        beat as f64 * self.beat_seconds
    }

    /// Song time at which the round starts.
    pub fn round_start(&self) -> f64 {
        self.beat_time(self.round_start)
    }

    /// Song time at which the preview reveals `slot` (beat-and-timing FR-002).
    pub fn reveal_time(&self, slot: u8) -> f64 {
        self.beat_time(self.round_start + i64::from(slot) - 1)
    }

    /// Song time of `slot` in the execution (beat-and-timing FR-002).
    pub fn slot_time(&self, slot: u8) -> f64 {
        self.beat_time(self.round_start + PREVIEW_BEATS + i64::from(slot) - 1)
    }

    /// Song time at which the execution, and so the round, ends.
    pub fn round_end(&self) -> f64 {
        self.beat_time(self.round_start + ROUND_BEATS)
    }

    /// Whether presses at `now` are ignored: before slot 1's window opens
    /// (beat-and-timing FR-003).
    pub fn in_preview(&self, now: f64) -> bool {
        now < self.slot_time(1) - WINDOW - EPSILON
    }

    /// Whether `slot` has been revealed by visual time `t` (combat FR-008).
    pub fn is_revealed(&self, slot: u8, t: f64) -> bool {
        t >= self.reveal_time(slot) - EPSILON
    }

    /// Where `t` falls in the round, or `None` before it starts.
    pub fn position(&self, t: f64) -> Option<Position> {
        let k = (t / self.beat_seconds + EPSILON).floor() as i64 - self.round_start;
        if !(0..ROUND_BEATS).contains(&k) {
            return None;
        }
        let m = i64::from(BEATS_PER_MEASURE);
        Some(Position {
            preview: k < PREVIEW_BEATS,
            bar: ((k % PREVIEW_BEATS) / m + 1) as u8,
            beat: (k % m + 1) as u8,
        })
    }

    /// Handles everything up to song time `now`: slots revealed, slots whose
    /// time has passed, then the keys pressed this frame, all at `now`, then
    /// the end of the round (judge-input-at-frame-time).
    pub fn update(&mut self, now: f64, keys: &[Key]) -> Vec<Step> {
        let mut steps = Vec::new();
        if self.is_over() {
            return steps;
        }
        while self.revealed < SLOTS && self.is_revealed(self.revealed + 1, now) {
            self.revealed += 1;
            steps.push(Step::Revealed {
                slot: self.revealed,
            });
        }
        self.resolve_due(now, &mut steps);
        if !self.in_preview(now) {
            for &key in keys {
                if self.is_over() {
                    break;
                }
                match key {
                    Key::Card(place) => self.fire(now, place, &mut steps),
                    Key::Parry => self.parry(now, &mut steps),
                }
            }
        }
        if !self.is_over() && now >= self.round_end() - EPSILON {
            self.resolve_due(now, &mut steps);
            steps.push(Step::RoundEnd {
                events: self.combat.finish_round(),
            });
            self.round_start += ROUND_BEATS;
            self.revealed = 0;
            self.next = 1;
        }
        steps
    }

    /// Resumes after a pause at song time `now` (demo FR-008): the round
    /// starts again from its preview on the next bar. Slots already played
    /// stay played.
    pub fn resume(&mut self, now: f64) {
        if self.is_over() {
            return;
        }
        self.round_start = self.next_bar(now);
        self.revealed = 0;
    }

    /// Lands unparryable notes on time, misses enemy notes whose window has
    /// closed, and passes open slots with no press as rests
    /// (beat-and-timing FR-009).
    fn resolve_due(&mut self, now: f64, steps: &mut Vec<Step>) {
        while self.next <= SLOTS && !self.is_over() {
            let slot = self.next;
            let t = self.slot_time(slot);
            let closed = now > t + WINDOW + EPSILON;
            match self.combat.note_at(slot) {
                Some(i) if self.combat.notes()[i].is_pending() => {
                    let parryable = self.combat.notes()[i].parryable();
                    let judgement = match parryable {
                        false if now >= t - EPSILON => None,
                        true if closed => Some(Judgement::Miss),
                        _ => break,
                    };
                    let events = self.combat.judge(i, Judgement::Miss);
                    steps.push(Step::Slot {
                        slot,
                        judgement,
                        events,
                    });
                }
                Some(_) => {}
                None if self.combat.play_at(slot).is_some() => {}
                None if closed => steps.push(Step::Slot {
                    slot,
                    judgement: None,
                    events: Vec::new(),
                }),
                None => break,
            }
            self.next += 1;
        }
    }

    /// The slot nearest `now` among those `matches` accepts.
    fn nearest(&self, now: f64, matches: impl Fn(u8) -> bool) -> Option<u8> {
        (1..=SLOTS).filter(|&s| matches(s)).min_by(|&a, &b| {
            let da = (self.slot_time(a) - now).abs();
            let db = (self.slot_time(b) - now).abs();
            da.total_cmp(&db)
        })
    }

    /// beat-and-timing FR-006..FR-008: a card key plays the nearest open slot.
    fn fire(&mut self, now: f64, place: usize, steps: &mut Vec<Step>) {
        if self.combat.hand().get(place).copied().flatten().is_none() {
            return;
        }
        let Some(slot) = self.nearest(now, |s| self.combat.is_open(s)) else {
            return;
        };
        // Already played, or passed as a rest.
        if slot < self.next || self.combat.play_at(slot).is_some() {
            return;
        }
        let (judgement, events) = match timing::grade(now - self.slot_time(slot)) {
            Some(grade) => match self.combat.fire(place, slot, grade) {
                Ok(events) => (Judgement::Hit(grade), events),
                Err(FireError::NoSuchCard | FireError::Over) => return,
                Err(e) => unreachable!("{e:?} on a checked slot"),
            },
            None => (Judgement::Miss, self.combat.miss_slot(slot)),
        };
        steps.push(Step::Slot {
            slot,
            judgement: Some(judgement),
            events,
        });
    }

    /// beat-and-timing FR-006..FR-008: Space answers the nearest enemy note
    /// that can be parried.
    fn parry(&mut self, now: f64, steps: &mut Vec<Step>) {
        let notes = self.combat.notes();
        let nearest = self.nearest(now, |s| {
            self.combat.note_at(s).is_some_and(|i| notes[i].parryable())
        });
        let Some(slot) = nearest else {
            return;
        };
        let Some(i) = self.combat.note_at(slot).filter(|&i| notes[i].is_pending()) else {
            return;
        };
        let judgement =
            timing::grade(now - self.slot_time(slot)).map_or(Judgement::Miss, Judgement::Hit);
        let events = self.combat.judge(i, judgement);
        steps.push(Step::Slot {
            slot,
            judgement: Some(judgement),
            events,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card::{self, *};
    use crate::combat::tests::{DUMMY, fight};
    use crate::combat::{Grade, NoteState, Play};
    use crate::enemy::EnemySpec;

    const BEAT: f64 = 0.5;

    fn encounter(enemies: Vec<EnemySpec>, order: &[Card]) -> Encounter {
        Encounter::start(fight(enemies, order), BEAT, 0.0)
    }

    fn judged(steps: &[Step]) -> Vec<(u8, Option<Judgement>)> {
        steps
            .iter()
            .filter_map(|s| match s {
                Step::Slot {
                    slot, judgement, ..
                } => Some((*slot, *judgement)),
                _ => None,
            })
            .collect()
    }

    fn revealed(steps: &[Step]) -> Vec<u8> {
        steps
            .iter()
            .filter_map(|s| match s {
                Step::Revealed { slot } => Some(*slot),
                _ => None,
            })
            .collect()
    }

    const PERFECT: Option<Judgement> = Some(Judgement::Hit(Grade::Perfect));
    const GOOD: Option<Judgement> = Some(Judgement::Hit(Grade::Good));
    const MISS: Option<Judgement> = Some(Judgement::Miss);
    const D: Key = Key::Card(0);

    #[test]
    fn a_round_is_two_bars_of_preview_then_two_of_execution() {
        let e = encounter(vec![DUMMY], &[]);
        assert_eq!(e.round_start(), 0.0);
        assert_eq!(e.reveal_time(1), 0.0);
        assert_eq!(e.reveal_time(8), 7.0 * BEAT);
        assert_eq!(e.slot_time(1), 8.0 * BEAT);
        assert_eq!(e.slot_time(8), 15.0 * BEAT);
        assert_eq!(e.round_end(), 16.0 * BEAT);
    }

    #[test]
    fn the_first_round_starts_on_the_next_bar() {
        let e = Encounter::start(fight(vec![DUMMY], &[]), BEAT, 9.2 * BEAT);
        assert_eq!(e.round_start(), 12.0 * BEAT);
        let e = Encounter::start(fight(vec![DUMMY], &[]), BEAT, 8.0 * BEAT);
        assert_eq!(e.round_start(), 8.0 * BEAT, "exactly on a bar");
    }

    #[test]
    fn the_position_names_the_half_bar_and_beat() {
        let e = encounter(vec![DUMMY], &[]);
        let at = |beats: f64| e.position(beats * BEAT);
        let p = |preview, bar, beat| Some(Position { preview, bar, beat });
        assert_eq!(at(0.0), p(true, 1, 1));
        assert_eq!(at(5.5), p(true, 2, 2));
        assert_eq!(at(8.0), p(false, 1, 1));
        assert_eq!(at(15.9), p(false, 2, 4));
        assert_eq!(at(16.0), None);
        assert_eq!(at(-1.0), None);
    }

    #[test]
    fn the_preview_reveals_each_slot_on_its_beat() {
        let mut e = encounter(vec![DUMMY], &[]);
        assert_eq!(revealed(&e.update(0.0, &[])), [1]);
        assert!(e.is_revealed(1, 0.0) && !e.is_revealed(2, 0.0));
        assert_eq!(revealed(&e.update(2.0 * BEAT + 0.01, &[])), [2, 3]);
        assert_eq!(revealed(&e.update(20.0, &[])), [4, 5, 6, 7, 8]);
    }

    #[test]
    fn presses_during_the_preview_are_ignored() {
        let mut e = encounter(vec![DUMMY], &[StickStrike]);
        let t1 = e.slot_time(1);
        assert!(judged(&e.update(1.0, &[D, Key::Parry])).is_empty());
        assert!(judged(&e.update(t1 - 0.101, &[D])).is_empty());
        assert_eq!(judged(&e.update(t1 - 0.1, &[D])), [(1, GOOD)]);
    }

    #[test]
    fn a_card_key_on_time_fires_its_card() {
        let mut e = encounter(vec![DUMMY], &[StickStrike, GuardRoll]);
        let t1 = e.slot_time(1);
        assert_eq!(judged(&e.update(t1 + 0.04, &[D])), [(1, PERFECT)]);
        let t2 = e.slot_time(2);
        assert_eq!(judged(&e.update(t2 - 0.041, &[Key::Card(1)])), [(2, GOOD)]);
        assert_eq!(e.combat().player().block, 4);
        assert!(matches!(
            e.combat().play_at(1),
            Some(Play::Fired {
                card: StickStrike,
                ..
            })
        ));
    }

    #[test]
    fn a_press_off_the_beat_spends_the_nearest_open_slot() {
        let mut e = encounter(vec![DUMMY], &[StickStrike]);
        let t2 = e.slot_time(2);
        // Slot 1 passes as a rest; the early press is nearest slot 2.
        assert_eq!(judged(&e.update(t2 - 0.2, &[D])), [(1, None), (2, MISS)]);
        assert_eq!(e.combat().play_at(2), Some(Play::Missed));
        // A press in slot 2's window is ignored now: it has been judged.
        assert!(judged(&e.update(t2, &[D])).is_empty());
        assert_eq!(e.combat().enemy(crate::enemy::EnemyId(0)).unwrap().hp, 99);
        assert!(!e.combat().finisher_ready(8));
    }

    #[test]
    fn an_open_slot_with_no_press_is_a_rest() {
        let mut e = encounter(vec![DUMMY], &[StickStrike]);
        let t1 = e.slot_time(1);
        assert!(judged(&e.update(t1 + 0.1, &[])).is_empty());
        assert_eq!(judged(&e.update(t1 + 0.101, &[])), [(1, None)]);
        // A late press nearest the rest is ignored.
        assert!(judged(&e.update(t1 + 0.2, &[D])).is_empty());
        assert_eq!(e.combat().play_at(1), None);
        assert!(e.combat().finisher_ready(8), "a rest is not a Miss");
    }

    #[test]
    fn card_keys_skip_enemy_notes_and_empty_places_do_nothing() {
        let mut e = encounter(vec![EnemySpec::skeleton([2, 6]), DUMMY], &[StickStrike]);
        let t2 = e.slot_time(2);
        // Slot 2 holds a Strike, so the press goes to the earlier of slots 1
        // and 3, which has passed as a rest: ignored.
        assert_eq!(judged(&e.update(t2, &[D])), [(1, None)]);
        assert_eq!(e.combat().notes()[0].state, NoteState::Pending);
        let t3 = e.slot_time(3);
        let steps = e.update(t3, &[Key::Card(3)]);
        assert_eq!(judged(&steps), [(2, MISS)], "the Strike; no press on 3");
        assert_eq!(e.combat().play_at(3), None);
    }

    #[test]
    fn an_unanswered_enemy_note_misses_when_its_window_closes() {
        let mut e = encounter(vec![EnemySpec::skeleton([2, 6])], &[]);
        let t2 = e.slot_time(2);
        let steps = e.update(t2 + 0.1, &[]);
        assert_eq!(judged(&steps), [(1, None)], "slot 1 rests; 2 still open");
        assert_eq!(judged(&e.update(t2 + 0.101, &[])), [(2, MISS)]);
        assert_eq!(e.combat().player().hp, 25);
    }

    #[test]
    fn space_parries_the_nearest_enemy_note() {
        let mut e = encounter(vec![EnemySpec::skeleton([2, 6])], &[]);
        let t2 = e.slot_time(2);
        assert_eq!(
            judged(&e.update(t2 + 0.03, &[Key::Parry])),
            [(1, None), (2, PERFECT)]
        );
        // Mashing: the nearest note was judged, so this is ignored.
        assert!(judged(&e.update(t2 + 0.3, &[Key::Parry])).is_empty());
        // Nearer slot 6: a Miss there at once.
        let t6 = e.slot_time(6);
        let steps = e.update(t6 - 0.3, &[Key::Parry]);
        assert_eq!(judged(&steps).last(), Some(&(6, MISS)));
        assert_eq!(e.combat().player().hp, 25);
    }

    #[test]
    fn an_unparryable_note_lands_on_time() {
        let mut e = encounter(vec![EnemySpec::slime(1)], &[]);
        let t7 = e.slot_time(7);
        assert_eq!(judged(&e.update(t7 - 0.001, &[])).last(), Some(&(6, None)));
        assert_eq!(e.combat().player().hp, 30);
        assert_eq!(judged(&e.update(t7, &[Key::Parry])), [(7, None)]);
        assert_eq!(e.combat().player().hp, 26);
    }

    #[test]
    fn a_long_frame_resolves_every_due_slot_in_order() {
        let mut e = encounter(vec![EnemySpec::skeleton([2, 6])], &[]);
        let steps = e.update(e.slot_time(7), &[]);
        let slots: Vec<u8> = judged(&steps).iter().map(|j| j.0).collect();
        assert_eq!(slots, [1, 2, 3, 4, 5, 6]);
        assert_eq!(e.combat().player().hp, 20);
    }

    #[test]
    fn the_round_ends_after_the_execution_and_the_next_follows() {
        let mut e = encounter(vec![DUMMY], &[StickStrike]);
        e.update(e.slot_time(1), &[D]);
        let end = e.round_end();
        let steps = e.update(end - 0.001, &[]);
        assert!(!steps.iter().any(|s| matches!(s, Step::RoundEnd { .. })));
        let steps = e.update(end, &[]);
        assert!(matches!(steps.last(), Some(Step::RoundEnd { .. })));
        assert_eq!(e.combat().round(), 2);
        assert_eq!(e.combat().groove().tier(), 2);
        assert_eq!(e.round_start(), end);
        assert_eq!(e.slot_time(1), end + 8.0 * BEAT);
        assert_eq!(revealed(&e.update(end, &[])), [1]);
    }

    #[test]
    fn resuming_restarts_the_round_from_its_preview_and_keeps_played_slots() {
        let mut e = encounter(vec![EnemySpec::skeleton([2, 6])], &[StickStrike]);
        let t1 = e.slot_time(1);
        e.update(t1, &[D]);
        e.update(e.slot_time(2), &[Key::Parry]);
        e.resume(t1 + 2.3);
        assert_eq!(e.round_start(), 16.0 * BEAT);
        assert!(!e.is_revealed(1, 15.0 * BEAT));
        let steps = e.update(16.0 * BEAT, &[]);
        assert_eq!(revealed(&steps), [1]);
        assert!(judged(&steps).is_empty(), "nothing judged twice");
        let t3 = e.slot_time(3);
        assert_eq!(judged(&e.update(t3, &[D])), [(3, PERFECT)]);
        assert_eq!(e.combat().player().hp, 30);
    }

    #[test]
    fn nothing_happens_once_the_room_is_over() {
        let mut e = encounter(vec![EnemySpec::bat(0)], &[SnareRoll]);
        for slot in [1, 3, 4] {
            let t = e.slot_time(slot);
            e.update(t, &[D, Key::Parry]);
        }
        assert!(e.is_over());
        assert!(e.update(e.round_end() + 1.0, &[D]).is_empty());
        let start = e.round_start();
        e.resume(100.0);
        assert_eq!(e.round_start(), start);
    }
}
