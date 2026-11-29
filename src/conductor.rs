//! The beat clock: song time from the music sink (audio-playback-is-the-beat-clock),
//! and the calibration offsets (beat-and-timing FR-010, FR-012).

use bevy::audio::AudioSinkPlayback;
use bevy::prelude::*;
use crypt_core::content::{DEFAULT_TEMPO, beat_seconds};
use crypt_core::timing::SongClock;

/// Marks the entity playing the music that drives the clock.
#[derive(Component)]
pub struct Music;

enum Source {
    Audio(SongClock),
    /// Set directly, for tests.
    #[cfg_attr(not(test), allow(dead_code))]
    Manual(f64),
}

#[derive(Resource)]
pub struct Conductor {
    source: Source,
    paused: bool,
}

impl Conductor {
    pub fn audio() -> Self {
        Conductor {
            source: Source::Audio(SongClock::new(1.0)),
            paused: false,
        }
    }

    #[cfg(test)]
    pub fn manual() -> Self {
        Conductor {
            source: Source::Manual(0.0),
            paused: false,
        }
    }

    /// Restarts at song time 0 for a song looping every `loop_len` seconds.
    pub fn reset(&mut self, loop_len: f64) {
        self.paused = false;
        self.source = match self.source {
            Source::Audio(_) => Source::Audio(SongClock::new(loop_len)),
            Source::Manual(_) => Source::Manual(0.0),
        };
    }

    /// Song time in seconds.
    pub fn song_time(&self) -> f64 {
        match &self.source {
            Source::Audio(clock) => clock.time(),
            Source::Manual(t) => *t,
        }
    }

    #[cfg(test)]
    pub fn set_manual_time(&mut self, t: f64) {
        if let Source::Manual(time) = &mut self.source {
            *time = t;
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
}

/// The player's calibration and tempo, kept for the session (demo Non-Goals).
#[derive(Resource)]
pub struct Settings {
    /// Seconds subtracted from song time when judging (beat-and-timing FR-010).
    pub input_offset: f64,
    /// Seconds added to song time when drawing beat-synced visuals (FR-012).
    pub visual_offset: f64,
    /// BPM, one of `TEMPOS` (beat-and-timing FR-001).
    pub tempo: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            input_offset: 0.0,
            visual_offset: 0.0,
            tempo: DEFAULT_TEMPO,
        }
    }
}

impl Settings {
    pub fn beat_seconds(&self) -> f64 {
        beat_seconds(self.tempo)
    }

    pub fn input_time(&self, conductor: &Conductor) -> f64 {
        conductor.song_time() - self.input_offset
    }

    pub fn visual_time(&self, conductor: &Conductor) -> f64 {
        conductor.song_time() + self.visual_offset
    }
}

/// Runs right after Bevy's input systems, before anything judges a press.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ConductorSet;

pub struct ConductorPlugin;

impl Plugin for ConductorPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Conductor>() {
            app.insert_resource(Conductor::audio());
        }
        app.init_resource::<Settings>().add_systems(
            PreUpdate,
            tick.in_set(ConductorSet).after(bevy::input::InputSystems),
        );
    }
}

/// A frame longer than this is logged as a hitch.
const HITCH: f64 = 0.1;
/// Song time moving this much more than the frame did is logged as a jump.
const JUMP: f64 = 0.05;

/// What the last tick saw, for logging changes.
#[derive(Default)]
struct Watch {
    position: Option<f64>,
    missing_sink: bool,
}

fn tick(
    mut conductor: ResMut<Conductor>,
    sinks: Query<&AudioSink, With<Music>>,
    time: Res<Time<Real>>,
    mut watch: Local<Watch>,
) {
    if conductor.paused {
        return;
    }
    let Source::Audio(clock) = &mut conductor.source else {
        return;
    };
    let Ok(sink) = sinks.single() else {
        if !watch.missing_sink {
            debug!("no music sink: the song clock is stopped");
            watch.missing_sink = true;
        }
        return;
    };
    if std::mem::take(&mut watch.missing_sink) {
        debug!("music sink found");
    }
    let dt = time.delta_secs_f64();
    let position = sink.position().as_secs_f64();
    let before = clock.time();
    let after = clock.update(position, dt);
    if dt > HITCH {
        warn!("frame hitch: {:.0} ms at song time {after:.3}", dt * 1000.0);
    }
    if after - before - dt > JUMP {
        warn!(
            "song clock jumped {:+.0} ms beyond the frame: {before:.3} -> {after:.3} (sink {position:.3})",
            (after - before - dt) * 1000.0
        );
    }
    if watch.position.is_some_and(|last| position + 1.0 < last) {
        debug!("song looped: sink {position:.3}, song time {after:.3}");
    }
    if sink.is_paused() {
        debug!("music sink is paused at {position:.3}");
    }
    watch.position = Some(position);
}

/// Pauses or resumes the music sink, if there is one.
pub fn set_music_paused<'a>(sinks: impl IntoIterator<Item = &'a AudioSink>, paused: bool) {
    debug!(paused, "music sink");
    for sink in sinks {
        if paused {
            sink.pause();
        } else {
            sink.play();
        }
    }
}
