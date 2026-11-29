//! Judging presses and keeping song time (beat-and-timing,
//! audio-playback-is-the-beat-clock).

use crate::combat::Grade;

/// Half-width of a beat's window, in seconds (beat-and-timing FR-006).
pub const WINDOW: f64 = 0.100;
/// Half-width of the Perfect band, in seconds (beat-and-timing FR-006).
pub const PERFECT: f64 = 0.040;

/// Tolerance for the inclusive bounds, so that a press computed as exactly
/// 40 ms off is not lost to floating-point rounding.
pub(crate) const EPSILON: f64 = 1e-9;

/// The grade of a press `delta` seconds from its beat, or `None` outside the
/// window (beat-and-timing FR-006). Both bounds are inclusive.
pub fn grade(delta: f64) -> Option<Grade> {
    let d = delta.abs();
    if d <= PERFECT + EPSILON {
        Some(Grade::Perfect)
    } else if d <= WINDOW + EPSILON {
        Some(Grade::Good)
    } else {
        None
    }
}

/// A difference above which the smoothed clock jumps to the sink's position.
pub const SNAP: f64 = 0.030;
/// How far each new sink reading pulls the smoothed clock towards it.
const GAIN: f64 = 0.2;

/// Song time derived from the music sink's playback position, smoothed by
/// frame time, never moving backwards (audio-playback-is-the-beat-clock).
#[derive(Clone, Debug)]
pub struct SongClock {
    loop_len: f64,
    time: f64,
    loops: u32,
    last_position: Option<f64>,
}

impl SongClock {
    /// A clock for a song that loops every `loop_len` seconds.
    pub fn new(loop_len: f64) -> Self {
        SongClock {
            loop_len,
            time: 0.0,
            loops: 0,
            last_position: None,
        }
    }

    /// Song time in seconds, counting every loop (beat-and-timing FR-004).
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Advances the clock by one frame of `dt` seconds, given the sink's
    /// reported `position` within the song.
    pub fn update(&mut self, position: f64, dt: f64) -> f64 {
        let Some(last) = self.last_position else {
            self.last_position = Some(position);
            self.time = position;
            return self.time;
        };
        if position + self.loop_len / 2.0 < last {
            self.loops += 1;
        }
        self.last_position = Some(position);
        // The sink's position steps in buffer-sized chunks. A new reading
        // happened at some point during the last frame: half a frame ago, on
        // average.
        let reported = position + f64::from(self.loops) * self.loop_len + dt / 2.0;
        let predicted = self.time + dt;
        let next = if position == last {
            predicted
        } else if (reported - predicted).abs() > SNAP {
            reported
        } else {
            predicted + (reported - predicted) * GAIN
        };
        self.time = next.max(self.time);
        self.time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_bounds_are_inclusive() {
        let t = 10.0;
        let at = |press: f64| grade(press - t);
        assert_eq!(at(t), Some(Grade::Perfect));
        assert_eq!(at(t + 0.040), Some(Grade::Perfect));
        assert_eq!(at(t - 0.040), Some(Grade::Perfect));
        assert_eq!(at(t + 0.041), Some(Grade::Good));
        assert_eq!(at(t - 0.041), Some(Grade::Good));
        assert_eq!(at(t + 0.100), Some(Grade::Good));
        assert_eq!(at(t - 0.100), Some(Grade::Good));
        assert_eq!(at(t + 0.101), None);
        assert_eq!(at(t - 0.101), None);
    }

    #[test]
    fn the_clock_follows_frames_between_sink_steps() {
        // Measured on the development machine: Bevy 0.20's sink position
        // advances in 44.9 ms steps. At 60 fps the smoothed clock stays
        // within 10 ms of the truth (audio-playback-is-the-beat-clock).
        let step = 0.0449;
        let frame = 1.0 / 60.0;
        let mut clock = SongClock::new(100.0);
        clock.update(0.0, 0.0);
        let mut worst: f64 = 0.0;
        for n in 1..=600 {
            let truth = n as f64 * frame;
            let position = (truth / step).floor() * step;
            let t = clock.update(position, frame);
            worst = worst.max((t - truth).abs());
        }
        assert!(worst < 0.010, "worst error {worst}");
    }

    #[test]
    fn the_clock_snaps_forward_after_a_hitch() {
        let mut clock = SongClock::new(100.0);
        clock.update(0.0, 0.0);
        clock.update(0.016, 0.016);
        // A 200 ms hitch: one long frame, and the sink has moved on.
        let t = clock.update(0.216, 0.016);
        assert!((t - 0.224).abs() < 1e-9, "{t}");
    }

    #[test]
    fn the_clock_never_moves_backwards() {
        let mut clock = SongClock::new(100.0);
        clock.update(1.0, 0.0);
        let before = clock.update(1.0, 0.1);
        let after = clock.update(1.02, 0.0);
        assert!(after >= before);
    }

    #[test]
    fn the_clock_counts_loops() {
        let mut clock = SongClock::new(10.0);
        clock.update(9.99, 0.0);
        let t = clock.update(0.01, 0.02);
        assert!((t - 10.01).abs() < 0.005, "{t}");
    }

    #[test]
    fn time_reports_the_last_update() {
        let mut clock = SongClock::new(100.0);
        clock.update(2.5, 0.0);
        assert_eq!(clock.time(), 2.5);
    }

    #[test]
    fn a_small_backward_jitter_is_not_a_loop() {
        let mut clock = SongClock::new(10.0);
        clock.update(5.0, 0.0);
        clock.update(4.99, 0.0);
        assert!(clock.time() < 6.0, "{}", clock.time());
    }

    #[test]
    fn small_differences_are_blended_not_snapped() {
        let mut clock = SongClock::new(100.0);
        clock.update(1.0, 0.0);
        // Predicted 1.010; the sink says 1.020 half a frame ago, so 1.025.
        // A fifth of the way there is 1.013.
        let t = clock.update(1.02, 0.01);
        assert!((t - 1.013).abs() < 1e-9, "{t}");
    }

    #[test]
    fn jitter_near_the_start_of_the_song_is_not_a_loop() {
        let mut clock = SongClock::new(10.0);
        clock.update(0.5, 0.0);
        clock.update(0.05, 0.0);
        assert!(clock.time() < 1.0, "{}", clock.time());
    }
}
