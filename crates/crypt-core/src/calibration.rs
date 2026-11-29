//! The input calibration screen's arithmetic (beat-and-timing FR-010, FR-011).

use crate::content::BEATS_PER_MEASURE;

/// Presses counted after the count-in (beat-and-timing FR-011).
pub const PRESSES: u32 = 8;
/// Presses further than this from every beat are left out.
pub const MAX_DELTA: f64 = 0.300;
/// Fewer valid presses than this asks the player to try again.
pub const MIN_VALID: usize = 6;
/// The input offset's range, in seconds (beat-and-timing FR-010).
pub const MAX_OFFSET: f64 = 0.200;

/// The median of the deltas within `MAX_DELTA`, if at least `MIN_VALID` of
/// them are, clamped to the offset's range.
pub fn propose_offset(deltas: &[f64]) -> Option<f64> {
    let mut valid: Vec<f64> = deltas
        .iter()
        .copied()
        .filter(|d| d.abs() <= MAX_DELTA)
        .collect();
    if valid.len() < MIN_VALID {
        return None;
    }
    valid.sort_by(f64::total_cmp);
    let mid = valid.len() / 2;
    let median = if valid.len().is_multiple_of(2) {
        (valid[mid - 1] + valid[mid]) / 2.0
    } else {
        valid[mid]
    };
    Some(median.clamp(-MAX_OFFSET, MAX_OFFSET))
}

/// One attempt on the calibration screen: a count-in measure starting at
/// song beat `start`, then eight counted beats.
#[derive(Clone, Debug)]
pub struct Attempt {
    beat_seconds: f64,
    start: i64,
    /// The first press for each counted beat, as press − beat.
    deltas: Vec<Option<f64>>,
}

impl Attempt {
    pub fn new(beat_seconds: f64, start: i64) -> Self {
        Attempt {
            beat_seconds,
            start,
            deltas: vec![None; PRESSES as usize],
        }
    }

    fn first_counted(&self) -> i64 {
        self.start + i64::from(BEATS_PER_MEASURE)
    }

    /// Which count-in beat (4, 3, 2, 1) is showing at `now`, if any.
    pub fn count_in_number(&self, now: f64) -> Option<u8> {
        let k = (now / self.beat_seconds).floor() as i64 - self.start;
        (0..i64::from(BEATS_PER_MEASURE))
            .contains(&k)
            .then(|| (i64::from(BEATS_PER_MEASURE) - k) as u8)
    }

    /// Records a press at raw song time `now`.
    pub fn press(&mut self, now: f64) {
        let nearest = (now / self.beat_seconds).round() as i64;
        let index = nearest - self.first_counted();
        if !(0..i64::from(PRESSES)).contains(&index) {
            return;
        }
        let delta = now - nearest as f64 * self.beat_seconds;
        let slot = &mut self.deltas[index as usize];
        if slot.is_none() && delta.abs() <= MAX_DELTA {
            *slot = Some(delta);
        }
    }

    /// Presses recorded so far.
    pub fn presses(&self) -> usize {
        self.deltas.iter().flatten().count()
    }

    /// Whether the last counted beat's presses can no longer arrive.
    pub fn is_finished(&self, now: f64) -> bool {
        let last = self.first_counted() + i64::from(PRESSES) - 1;
        now > last as f64 * self.beat_seconds + MAX_DELTA
    }

    /// The proposed offset, or `None` to try again.
    pub fn proposal(&self) -> Option<f64> {
        let deltas: Vec<f64> = self.deltas.iter().flatten().copied().collect();
        propose_offset(&deltas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_proposal_is_the_median_not_the_mean() {
        // Wrong-answer: the mean, which one stray press drags.
        let d = [0.030, 0.032, 0.028, 0.031, 0.029, 0.030, 0.033, 0.250];
        assert!((propose_offset(&d).unwrap() - 0.0305).abs() < 1e-9);
    }

    #[test]
    fn presses_beyond_300_ms_are_left_out_and_six_are_needed() {
        let d = [0.02, 0.02, 0.02, 0.02, 0.02, 0.31, 0.4, -0.5];
        assert_eq!(propose_offset(&d), None);
        let d = [0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.4, -0.5];
        assert!((propose_offset(&d).unwrap() - 0.02).abs() < 1e-9);
    }

    #[test]
    fn the_offset_is_clamped_to_its_range() {
        assert_eq!(propose_offset(&[0.29; 8]), Some(0.2));
        assert_eq!(propose_offset(&[-0.29; 8]), Some(-0.2));
    }

    #[test]
    fn an_attempt_counts_only_the_eight_beats_after_the_count_in() {
        let b = 0.5;
        let mut a = Attempt::new(b, 4); // count-in on song beats 4..7
        a.press(5.0 * b); // during the count-in: not counted
        for g in 8..16 {
            a.press(g as f64 * b + 0.04);
        }
        a.press(16.0 * b); // after the eighth: not counted
        assert_eq!(a.presses(), 8);
        assert!((a.proposal().unwrap() - 0.04).abs() < 1e-9);
        assert!(!a.is_finished(15.0 * b + 0.3));
        assert!(a.is_finished(15.0 * b + 0.301));
        assert_eq!(a.count_in_number(4.0 * b), Some(4));
        assert_eq!(a.count_in_number(7.5 * b), Some(1));
        assert_eq!(a.count_in_number(8.0 * b), None);
    }

    #[test]
    fn only_the_first_press_per_beat_counts() {
        let b = 0.5;
        let mut a = Attempt::new(b, 0);
        a.press(4.0 * b + 0.01);
        a.press(4.0 * b + 0.2);
        assert_eq!(a.presses(), 1);
    }

    #[test]
    fn a_press_nearest_a_counted_beat_but_over_300_ms_away_is_left_out() {
        // At 0.8 s per beat, a press 310 ms late is still nearest its beat.
        let b = 0.8;
        let mut a = Attempt::new(b, 0);
        a.press(4.0 * b + 0.31);
        assert_eq!(a.presses(), 0);
    }

    #[test]
    fn a_second_press_does_not_replace_the_first() {
        let b = 0.5;
        let mut a = Attempt::new(b, 0);
        for g in 4..10 {
            a.press(g as f64 * b + 0.01);
            a.press(g as f64 * b + 0.2);
        }
        assert!((a.proposal().unwrap() - 0.01).abs() < 1e-9);
    }
}
