//! A room played against the music: composing while the song loops, then a
//! count-in and a performed measure in which every note is judged exactly
//! once (beat-and-timing FR-002..FR-009, combat FR-003, FR-010).

use crate::combat::{Combat, CombatEvent, Judgement, NoteKey, NoteState, Phase};
use crate::content::{BEATS_PER_MEASURE, BEATS_PER_SLOT, STAFF_BEATS};
use crate::timing::{self, EPSILON, WINDOW};

/// Something that happened while updating the room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// A note was judged; `None` for an unparryable note that just landed.
    Note {
        slot: u8,
        judgement: Option<Judgement>,
        events: Vec<CombatEvent>,
    },
    /// The measure ended and the next turn's composing began (combat FR-014).
    MeasureEnd { events: Vec<CombatEvent> },
}

/// A room in progress, scheduled on the song's beat grid. Song beat `g`
/// falls at `g × beat_seconds`; song beat 0 is a downbeat.
#[derive(Clone, Debug)]
pub struct Encounter {
    combat: Combat,
    beat_seconds: f64,
    /// The song beat on which slot 1 of the performed measure falls; always a
    /// downbeat.
    measure: i64,
    /// Song time before which presses are ignored (beat-and-timing FR-003).
    count_in_end: f64,
}

impl Encounter {
    /// Starts a room in its first composing phase (demo FR-004).
    pub fn start(combat: Combat, beat_seconds: f64) -> Self {
        Encounter {
            combat,
            beat_seconds,
            measure: 0,
            count_in_end: 0.0,
        }
    }

    pub fn combat(&self) -> &Combat {
        &self.combat
    }

    /// The fight, while it can be composed (combat FR-007..FR-009).
    pub fn composing(&mut self) -> Option<&mut Combat> {
        (self.combat.phase() == Phase::Composing && self.combat.outcome().is_none())
            .then_some(&mut self.combat)
    }

    pub fn is_performing(&self) -> bool {
        self.combat.phase() == Phase::Performing && self.combat.outcome().is_none()
    }

    /// Ends composing at song time `now`: the count-in starts on the song's
    /// next downbeat, and the measure follows it (beat-and-timing FR-003).
    pub fn perform(&mut self, now: f64) {
        if self.composing().is_none() {
            return;
        }
        self.combat.perform();
        let first = (now / self.beat_seconds - EPSILON).ceil() as i64;
        let m = i64::from(BEATS_PER_MEASURE);
        let downbeat = (first + m - 1).div_euclid(m) * m;
        self.measure = downbeat + m;
        self.set_count_in_end();
    }

    /// Song time of `slot` in the performed measure (beat-and-timing FR-002).
    pub fn slot_time(&self, slot: u8) -> f64 {
        (self.measure + i64::from(slot - 1) * i64::from(BEATS_PER_SLOT)) as f64 * self.beat_seconds
    }

    /// Song time at which the performed measure ends.
    pub fn measure_end(&self) -> f64 {
        (self.measure + i64::from(STAFF_BEATS)) as f64 * self.beat_seconds
    }

    /// Whether `now` is in a count-in: presses are ignored until the first
    /// note still to be judged opens its window (beat-and-timing FR-003).
    pub fn in_count_in(&self, now: f64) -> bool {
        self.is_performing() && now < self.count_in_end - EPSILON
    }

    /// The count shown at `now`: 4, 3, 2, 1 on the count-in's beats, or `None`.
    pub fn count_in_number(&self, now: f64) -> Option<u8> {
        if !self.in_count_in(now) {
            return None;
        }
        let beat = (now / self.beat_seconds + EPSILON).floor() as i64;
        let k = beat - (self.measure - i64::from(BEATS_PER_MEASURE));
        (0..i64::from(BEATS_PER_MEASURE))
            .contains(&k)
            .then(|| (i64::from(BEATS_PER_MEASURE) - k) as u8)
    }

    /// Handles everything up to song time `now`: notes whose time has come,
    /// then the keys pressed this frame, all at `now`, then the end of the
    /// measure (judge-input-at-frame-time).
    pub fn update(&mut self, now: f64, keys: &[NoteKey]) -> Vec<Step> {
        let mut steps = Vec::new();
        if !self.is_performing() {
            return steps;
        }
        self.resolve_due(now, &mut steps);
        for &key in keys {
            if !self.is_performing() {
                break;
            }
            if !self.in_count_in(now) {
                self.press(now, key, &mut steps);
            }
        }
        if self.is_performing()
            && !self.combat.has_pending_notes()
            && now >= self.measure_end() - EPSILON
        {
            steps.push(Step::MeasureEnd {
                events: self.combat.finish_turn(),
            });
        }
        steps
    }

    /// Resumes after a pause at song time `now` (demo FR-008). The rest of
    /// the measure moves by whole measures until a full count-in fits.
    pub fn resume(&mut self, now: f64) {
        if !self.is_performing() {
            return;
        }
        let m = i64::from(BEATS_PER_MEASURE);
        while ((self.measure - m) as f64 * self.beat_seconds) < now - EPSILON {
            self.measure += m;
        }
        self.set_count_in_end();
    }

    fn set_count_in_end(&mut self) {
        let first = self
            .next_pending()
            .map_or(1, |i| self.combat.notes()[i].slot);
        self.count_in_end = self.slot_time(first) - WINDOW;
    }

    /// The pending note that comes first.
    fn next_pending(&self) -> Option<usize> {
        let notes = self.combat.notes();
        (0..notes.len())
            .filter(|&i| notes[i].is_pending())
            .min_by_key(|&i| notes[i].slot)
    }

    /// Lands unparryable notes on time, and misses notes whose window has
    /// closed (beat-and-timing FR-009).
    fn resolve_due(&mut self, now: f64, steps: &mut Vec<Step>) {
        while self.is_performing() {
            let Some(i) = self.next_pending() else {
                break;
            };
            let note = self.combat.notes()[i];
            let t = self.slot_time(note.slot);
            let judgement = match self.combat.key_of(&note) {
                None if now >= t - EPSILON => None,
                Some(_) if now > t + WINDOW + EPSILON => Some(Judgement::Miss),
                _ => break,
            };
            let events = self.combat.judge(i, judgement.unwrap_or(Judgement::Miss));
            steps.push(Step::Note {
                slot: note.slot,
                judgement,
                events,
            });
        }
    }

    /// beat-and-timing FR-006..FR-008: a press is matched to the nearest note
    /// of its kind: any player note for a colour, an enemy note for parry. A
    /// colour other than the note's is a Miss on it.
    fn press(&mut self, now: f64, key: NoteKey, steps: &mut Vec<Step>) {
        let notes = self.combat.notes();
        let same_kind = |i: usize| {
            matches!(
                (self.combat.key_of(&notes[i]), key),
                (Some(NoteKey::Hit(_)), NoteKey::Hit(_)) | (Some(NoteKey::Parry), NoteKey::Parry)
            )
        };
        let nearest = (0..notes.len())
            .filter(|&i| same_kind(i) && notes[i].state != NoteState::Removed)
            .min_by(|&a, &b| {
                let da = (self.slot_time(notes[a].slot) - now).abs();
                let db = (self.slot_time(notes[b].slot) - now).abs();
                da.total_cmp(&db)
            });
        let Some(i) = nearest.filter(|&i| notes[i].is_pending()) else {
            return;
        };
        let slot = notes[i].slot;
        let judgement = match timing::grade(now - self.slot_time(slot)) {
            Some(grade) if self.combat.key_of(&notes[i]) == Some(key) => Judgement::Hit(grade),
            _ => Judgement::Miss,
        };
        let events = self.combat.judge(i, judgement);
        steps.push(Step::Note {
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
    use crate::card::CardColor;
    use crate::combat::Grade;
    use crate::combat::tests::DUMMY;
    use crate::content::Room;
    use crate::enemy::EnemySpec;

    const BEAT: f64 = 0.5;

    fn encounter(enemies: Vec<EnemySpec>, order: &[Card]) -> Encounter {
        let room = Room {
            name: "test",
            base_gold: 10,
            enemies,
        };
        Encounter::start(Combat::with_draw_order(&room, order.to_vec(), 30), BEAT)
    }

    /// A Stick Strike on slot 1 against a Dummy, performed from song time 0:
    /// count-in on song beats 0..3, slot 1 at song beat 4.
    fn striking() -> Encounter {
        let mut e = encounter(vec![DUMMY], &[StickStrike, StickStrike]);
        e.composing().unwrap().place(0, 1).unwrap();
        e.perform(0.0);
        e
    }

    fn judged(steps: &[Step]) -> Vec<(u8, Option<Judgement>)> {
        steps
            .iter()
            .filter_map(|s| match s {
                Step::Note {
                    slot, judgement, ..
                } => Some((*slot, *judgement)),
                Step::MeasureEnd { .. } => None,
            })
            .collect()
    }

    const PERFECT: Option<Judgement> = Some(Judgement::Hit(Grade::Perfect));
    const GOOD: Option<Judgement> = Some(Judgement::Hit(Grade::Good));
    const MISS: Option<Judgement> = Some(Judgement::Miss);
    const RED: NoteKey = NoteKey::Hit(CardColor::Red);
    const BLUE: NoteKey = NoteKey::Hit(CardColor::Blue);

    #[test]
    fn a_note_hit_with_another_colour_is_a_miss() {
        let mut e = striking();
        let t1 = e.slot_time(1);
        assert_eq!(judged(&e.update(t1, &[BLUE])), [(1, MISS)]);
        // Its window is spent: the right colour now finds nothing pending.
        assert!(judged(&e.update(t1 + 0.02, &[RED])).is_empty());
    }

    #[test]
    fn each_card_is_hit_with_its_own_colour() {
        let mut e = encounter(vec![DUMMY], &[StickStrike, GuardRoll]);
        let c = e.composing().unwrap();
        c.place(0, 1).unwrap();
        c.place(1, 3).unwrap();
        e.perform(0.0);
        let (t1, t3) = (e.slot_time(1), e.slot_time(3));
        assert_eq!(judged(&e.update(t1, &[RED])), [(1, PERFECT)]);
        assert_eq!(judged(&e.update(t3, &[BLUE])), [(3, PERFECT)]);
    }

    #[test]
    fn composing_is_not_timed() {
        let mut e = encounter(vec![EnemySpec::skeleton(1)], &[StickStrike]);
        assert!(e.update(100.0, &[RED]).is_empty());
        assert!(e.composing().is_some());
        assert!(!e.is_performing());
        assert_eq!(e.count_in_number(1.0), None);
    }

    #[test]
    fn the_count_in_starts_on_the_next_downbeat() {
        let e = striking();
        assert_eq!(e.slot_time(1), 4.0 * BEAT);
        assert_eq!(e.slot_time(2), 5.0 * BEAT);
        assert_eq!(e.measure_end(), 12.0 * BEAT);
        assert_eq!(e.count_in_number(0.0), Some(4));
        assert_eq!(e.count_in_number(3.0 * BEAT + 0.01), Some(1));
        assert_eq!(e.count_in_number(4.0 * BEAT), None);
        // Ending composing mid-measure waits for the next downbeat.
        let mut e = encounter(vec![DUMMY], &[]);
        e.perform(9.2 * BEAT);
        assert_eq!(e.slot_time(1), 16.0 * BEAT);
        assert_eq!(e.count_in_number(10.0 * BEAT), None);
        assert_eq!(e.count_in_number(12.0 * BEAT), Some(4));
        // Exactly on a downbeat, that downbeat starts the count-in.
        let mut e = encounter(vec![DUMMY], &[]);
        e.perform(8.0 * BEAT);
        assert_eq!(e.slot_time(1), 12.0 * BEAT);
        assert!(e.composing().is_none());
        e.perform(20.0); // already performing: no change
        assert_eq!(e.slot_time(1), 12.0 * BEAT);
    }

    #[test]
    fn presses_during_the_count_in_are_ignored() {
        let mut e = striking();
        let t1 = e.slot_time(1);
        assert!(e.update(1.0 * BEAT, &[RED]).is_empty());
        assert!(e.update(t1 - 0.101, &[RED]).is_empty());
        let steps = e.update(t1 - 0.1, &[RED]);
        assert_eq!(judged(&steps), [(1, GOOD)]);
    }

    #[test]
    fn a_note_with_no_press_misses_when_its_window_closes() {
        let mut e = striking();
        let t1 = e.slot_time(1);
        assert!(e.update(t1 + 0.1, &[]).is_empty());
        assert_eq!(judged(&e.update(t1 + 0.101, &[])), [(1, MISS)]);
    }

    #[test]
    fn a_second_press_on_a_judged_note_is_ignored() {
        let mut e = striking();
        let t1 = e.slot_time(1);
        assert_eq!(judged(&e.update(t1 + 0.01, &[RED])), [(1, PERFECT)]);
        assert!(e.update(t1 + 0.05, &[RED]).is_empty());
        assert!(e.update(t1 + 0.15, &[RED]).is_empty(), "nearer slot 1");
    }

    #[test]
    fn an_early_press_outside_the_window_misses_the_nearest_note() {
        let mut e = encounter(vec![DUMMY], &[StickStrike, StickStrike]);
        let c = e.composing().unwrap();
        c.place(0, 1).unwrap();
        c.place(1, 3).unwrap();
        e.perform(0.0);
        let t1 = e.slot_time(1);
        let t3 = e.slot_time(3);
        e.update(t1, &[RED]);
        let steps = e.update(t3 - 0.15, &[RED]);
        assert_eq!(judged(&steps), [(3, MISS)]);
        assert!(e.combat().placements()[1].failed);
    }

    #[test]
    fn each_key_is_judged_only_against_its_own_notes() {
        let mut e = encounter(vec![EnemySpec::skeleton(3)], &[StickStrike]);
        e.composing().unwrap().place(0, 1).unwrap();
        e.perform(0.0);
        let t1 = e.slot_time(1);
        // The parry key on the player's note: its nearest parry note is slot 3,
        // 500 ms away, so it misses that.
        let steps = e.update(t1, &[NoteKey::Parry]);
        assert_eq!(judged(&steps), [(3, MISS)]);
        let steps = e.update(t1 + 0.01, &[RED]);
        assert_eq!(judged(&steps), [(1, PERFECT)]);
    }

    #[test]
    fn a_parry_on_time_is_graded() {
        let mut e = encounter(vec![EnemySpec::skeleton(3)], &[]);
        e.perform(0.0);
        let steps = e.update(e.slot_time(3) + 0.05, &[NoteKey::Parry]);
        assert_eq!(judged(&steps), [(3, GOOD)]);
        assert_eq!(e.combat().player().hp, 28);
    }

    #[test]
    fn an_unparryable_note_lands_on_time_by_itself() {
        let mut e = encounter(vec![EnemySpec::slime(1)], &[]);
        e.perform(0.0);
        let t7 = e.slot_time(7);
        assert!(e.update(t7 - 0.01, &[]).is_empty());
        assert_eq!(judged(&e.update(t7, &[])), [(7, None)]);
        assert_eq!(e.combat().player().hp, 26);
        // The parry key never answers it.
        let mut e = encounter(vec![EnemySpec::slime(1)], &[]);
        e.perform(0.0);
        assert!(
            e.update(e.slot_time(7) - 0.05, &[NoteKey::Parry])
                .is_empty()
        );
    }

    #[test]
    fn the_measure_ends_on_time_and_composing_begins() {
        let mut e = striking();
        let t1 = e.slot_time(1);
        e.update(t1, &[RED]);
        assert!(e.update(e.measure_end() - 0.01, &[]).is_empty());
        let steps = e.update(e.measure_end(), &[]);
        assert!(matches!(steps.last(), Some(Step::MeasureEnd { .. })));
        assert_eq!(e.combat().turn(), 2);
        assert!(e.composing().is_some());
    }

    #[test]
    fn several_due_notes_resolve_in_order_then_the_measure_ends() {
        let mut e = encounter(vec![EnemySpec::skeleton(2)], &[StickStrike, StickStrike]);
        let c = e.composing().unwrap();
        c.place(0, 1).unwrap();
        c.place(1, 3).unwrap();
        e.perform(0.0);
        let steps = e.update(e.measure_end() + 1.0, &[]);
        // A Miss fails only its own card, so slot 3 is still judged.
        assert_eq!(judged(&steps), [(1, MISS), (2, MISS), (3, MISS)]);
        assert!(matches!(steps.last(), Some(Step::MeasureEnd { .. })));
    }

    #[test]
    fn resuming_moves_the_rest_of_the_measure_by_whole_measures() {
        let mut e = encounter(vec![DUMMY], &[StickStrike, StickStrike]);
        let c = e.composing().unwrap();
        c.place(0, 1).unwrap();
        c.place(1, 5).unwrap();
        e.perform(0.0);
        let t1 = e.slot_time(1);
        e.update(t1, &[RED]);
        let old_t5 = e.slot_time(5);
        // Paused just after slot 1, resumed at the same song time: the next
        // count-in starts on the following downbeat, two measures on.
        e.resume(t1 + 0.1);
        assert_eq!(e.slot_time(5), old_t5 + 8.0 * BEAT);
        assert!(e.in_count_in(t1 + 0.2));
        assert_eq!(
            e.count_in_number(t1 + 0.2),
            None,
            "waiting for the downbeat"
        );
        assert_eq!(e.count_in_number(t1 + 4.0 * BEAT), Some(4));
        // Presses wait for slot 5's window, not slot 1's.
        let t5 = e.slot_time(5);
        assert!(e.update(t5 - 0.15, &[RED]).is_empty());
        assert_eq!(judged(&e.update(t5, &[RED])), [(5, PERFECT)]);
    }

    #[test]
    fn resuming_while_composing_or_long_before_a_count_in_changes_nothing() {
        let mut e = encounter(vec![DUMMY], &[]);
        e.resume(5.0);
        assert!(e.composing().is_some());
        e.perform(9.2 * BEAT);
        let t1 = e.slot_time(1);
        e.resume(9.5 * BEAT);
        assert_eq!(e.slot_time(1), t1);
    }

    #[test]
    fn presses_at_frame_times_grade_perfect_at_120_fps() {
        // judge-input-at-frame-time: a press exactly on a note is seen on the
        // next frame, at most 8.3 ms late.
        let frame = 1.0 / 120.0;
        let mut perfect = 0;
        let mut e = encounter(vec![DUMMY], &[GuardRoll; 4]);
        for _ in 0..10 {
            let c = e.composing().unwrap();
            for (place, start) in [1, 3, 5, 7].into_iter().enumerate() {
                c.place(place, start).unwrap();
            }
            let now = e.combat().turn() as f64 * 10.0;
            e.perform(now);
            let times: Vec<f64> = [1, 3, 5, 7].map(|s| e.slot_time(s)).into();
            for t in times {
                let seen = ((t / frame).floor() + 1.0) * frame;
                perfect += judged(&e.update(seen, &[BLUE]))
                    .iter()
                    .filter(|(_, j)| *j == PERFECT)
                    .count();
            }
            e.update(e.measure_end(), &[]);
        }
        assert_eq!(perfect, 40);
    }
}
