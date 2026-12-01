//! The demo song in two parts, the calibration click and the staff's
//! one-shot sounds, synthesised at startup as WAV data
//! (procedural-placeholder-assets, staff-sounds). Every beat's first sample is its
//! onset, so song time and the beat grid agree exactly.

use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::prelude::*;
use crypt_core::content::{BEATS_PER_MEASURE, SONG_TEMPOS, TEMPOS, beat_seconds};

use bevy::audio::{AudioSinkPlayback, Volume};
use crypt_core::combat::Phase;

use crate::conductor::{Conductor, Music, Settings};
use crate::run::{AppState, RunState};
use crate::sfx::{PlaySfx, Sfx};

/// 46.2 kHz: a whole number of samples per beat at every tempo from 70 to
/// 120 BPM in steps of 10 (44.1 kHz misses 110).
pub const SAMPLE_RATE: u32 = 46_200;
/// The song loops every eight measures (beat-and-timing FR-004).
pub const SONG_MEASURES: u32 = 8;

/// Samples per beat at `bpm`: a whole number at every song tempo
/// (procedural-placeholder-assets).
pub fn beat_samples(bpm: u32) -> usize {
    (SAMPLE_RATE * 60 / bpm) as usize
}

pub fn song_seconds(bpm: u32) -> f64 {
    f64::from(SONG_MEASURES * BEATS_PER_MEASURE) * beat_seconds(bpm)
}

/// The click loops every measure.
pub fn click_seconds(bpm: u32) -> f64 {
    f64::from(BEATS_PER_MEASURE) * beat_seconds(bpm)
}

/// The song's two parts and the click at each tempo, and the staff's
/// one-shot sounds.
#[derive(Resource)]
pub struct Tracks {
    kits: Vec<(u32, Handle<AudioSource>)>,
    bands: Vec<(u32, Handle<AudioSource>)>,
    clicks: Vec<(u32, Handle<AudioSource>)>,
    shots: Vec<(Sfx, Handle<AudioSource>)>,
}

/// Marks the entity playing the song's kit (staff-sounds FR-006).
#[derive(Component)]
pub struct Kit;

/// The tempo a song part is playing at.
#[derive(Component)]
pub struct SongTempo(pub u32);

/// The kit's volume during a performance or an audition (staff-sounds FR-007).
pub const DUCKED: f32 = 0.3;

impl Tracks {
    fn at(tracks: &[(u32, Handle<AudioSource>)], bpm: u32) -> Handle<AudioSource> {
        tracks
            .iter()
            .find(|(t, _)| *t == bpm)
            .map(|(_, h)| h.clone())
            .expect("a track for every song tempo")
    }
}

pub struct SynthPlugin;

impl Plugin for SynthPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, synthesise)
            .add_systems(OnEnter(AppState::Calibration), play_click)
            .add_systems(
                Update,
                (
                    play_sfx,
                    (play_song, duck_kit).run_if(resource_exists::<RunState>),
                )
                    .run_if(in_state(AppState::Run)),
            );
    }
}

/// Whether a song part is already playing at `tempo`.
fn song_playing(tempos: impl IntoIterator<Item = u32>, tempo: u32) -> bool {
    tempos.into_iter().any(|t| t == tempo)
}

/// Plays the song at the room's tempo, starting it over whenever the tempo
/// changes: at the start of the run and of each faster room. The band
/// drives the song clock; the kit loops with it (staff-sounds FR-006).
fn play_song(
    mut commands: Commands,
    tracks: Res<Tracks>,
    run: Res<RunState>,
    mut conductor: ResMut<Conductor>,
    playing: Query<(Entity, &SongTempo)>,
) {
    if song_playing(playing.iter().map(|(_, t)| t.0), run.tempo) {
        return;
    }
    for (entity, _) in &playing {
        commands.entity(entity).despawn();
    }
    debug!("song at {} BPM", run.tempo);
    conductor.reset(song_seconds(run.tempo));
    commands.spawn((
        AudioPlayer(Tracks::at(&tracks.bands, run.tempo)),
        PlaybackSettings::LOOP,
        Music,
        SongTempo(run.tempo),
        DespawnOnExit(AppState::Run),
    ));
    commands.spawn((
        AudioPlayer(Tracks::at(&tracks.kits, run.tempo)),
        PlaybackSettings::LOOP,
        Kit,
        SongTempo(run.tempo),
        DespawnOnExit(AppState::Run),
    ));
}

fn play_sfx(mut commands: Commands, mut cues: MessageReader<PlaySfx>, tracks: Res<Tracks>) {
    for cue in cues.read() {
        if let Some((_, shot)) = tracks.shots.iter().find(|(s, _)| *s == cue.sfx) {
            commands.spawn((
                AudioPlayer(shot.clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(cue.volume)),
                DespawnOnExit(AppState::Run),
            ));
        }
    }
}

/// Whether the kit steps back: during a performance, from its count-in to
/// the end of its measure, and during an audition (staff-sounds FR-007, FR-008).
pub fn kit_ducked(run: &RunState) -> bool {
    run.combat().phase() == Phase::Performing || run.audition.is_some()
}

fn duck_kit(run: Res<RunState>, mut kits: Query<&mut AudioSink, With<Kit>>) {
    let volume = Volume::Linear(if kit_ducked(&run) { DUCKED } else { 1.0 });
    for mut sink in &mut kits {
        if sink.volume() != volume {
            sink.set_volume(volume);
        }
    }
}

fn play_click(mut commands: Commands, tracks: Res<Tracks>, settings: Res<Settings>) {
    commands.spawn((
        AudioPlayer(Tracks::at(&tracks.clicks, settings.tempo)),
        PlaybackSettings::LOOP,
        Music,
        DespawnOnExit(AppState::Calibration),
    ));
}

fn synthesise(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut add = |samples: Vec<f32>| {
        sources.add(AudioSource {
            bytes: Arc::from(wav(&samples)),
        })
    };
    let kits = SONG_TEMPOS.map(|bpm| (bpm, add(kit(bpm)))).into();
    let bands = SONG_TEMPOS.map(|bpm| (bpm, add(band(bpm)))).into();
    let clicks = TEMPOS.map(|bpm| (bpm, add(click(bpm)))).into();
    let shots = Sfx::ALL.map(|s| (s, add(one_shot(s)))).into();
    commands.insert_resource(Tracks {
        kits,
        bands,
        clicks,
        shots,
    });
}

/// 16-bit mono PCM WAV.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend(b"RIFF");
    out.extend((36 + data_len).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend(SAMPLE_RATE.to_le_bytes());
    out.extend((SAMPLE_RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend(v.to_le_bytes());
    }
    out
}

/// Deterministic white noise.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn add(buf: &mut [f32], start: usize, voice: impl Iterator<Item = f32>) {
    let start = start.min(buf.len());
    for (s, v) in buf[start..].iter_mut().zip(voice) {
        *s += v;
    }
}

fn seconds(n: usize) -> f32 {
    n as f32 / SAMPLE_RATE as f32
}

fn kick(gain: f32) -> impl Iterator<Item = f32> {
    let len = (0.35 * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0f32;
    (0..len).map(move |n| {
        let t = seconds(n);
        let freq = 45.0 + 95.0 * (-t * 30.0).exp();
        phase += TAU * freq / SAMPLE_RATE as f32;
        phase.sin() * (-t * 9.0).exp() * gain
    })
}

fn snare(noise: &mut Noise, gain: f32) -> Vec<f32> {
    let len = (0.22 * SAMPLE_RATE as f32) as usize;
    (0..len)
        .map(|n| {
            let t = seconds(n);
            (noise.next() * (-t * 22.0).exp() * 0.7 + (TAU * 190.0 * t).sin() * (-t * 30.0).exp())
                * gain
        })
        .collect()
}

fn hat(noise: &mut Noise, gain: f32) -> Vec<f32> {
    let len = (0.06 * SAMPLE_RATE as f32) as usize;
    let mut last = 0.0;
    (0..len)
        .map(|n| {
            let x = noise.next();
            let high = x - last;
            last = x;
            high * (-seconds(n) * 70.0).exp() * gain
        })
        .collect()
}

fn note(freq: f32, len: f32, gain: f32, square: bool) -> impl Iterator<Item = f32> {
    let n = (len * SAMPLE_RATE as f32) as usize;
    (0..n).map(move |i| {
        let t = seconds(i);
        let wave = if square {
            if (t * freq).fract() < 0.5 { 1.0 } else { -1.0 }
        } else {
            // A soft saw.
            2.0 * (t * freq).fract() - 1.0
        };
        let attack = (t / 0.005).min(1.0);
        wave * attack * (-t * 5.0).exp() * gain
    })
}

/// Eight measures in A minor at `bpm`: Am, F, C, G, twice.
/// The whole song, kit and band together.
#[cfg(test)]
pub fn song(bpm: u32) -> Vec<f32> {
    let (kit, band) = song_parts(bpm);
    kit.iter().zip(&band).map(|(k, b)| master(k + b)).collect()
}

/// The song's kick and snare (staff-sounds FR-006).
pub fn kit(bpm: u32) -> Vec<f32> {
    song_parts(bpm).0.into_iter().map(master).collect()
}

/// The song's bass, melody and hi-hats (staff-sounds FR-006).
pub fn band(bpm: u32) -> Vec<f32> {
    song_parts(bpm).1.into_iter().map(master).collect()
}

/// Soft saturation and level for a finished track.
fn master(s: f32) -> f32 {
    s.tanh() * 0.8
}

/// The two parts of the song, before mastering: the kit and the band.
fn song_parts(bpm: u32) -> (Vec<f32>, Vec<f32>) {
    let beat_len = beat_samples(bpm);
    let beats = (SONG_MEASURES * BEATS_PER_MEASURE) as usize;
    let mut kit = vec![0.0f32; beats * beat_len];
    let mut buf = vec![0.0f32; beats * beat_len];
    let mut noise = Noise(0x1234_5678);
    let eighth = beat_len / 2;
    let roots = [110.0, 87.31, 130.81, 98.0];
    // A minor pentatonic melody, one note per beat, per chord.
    let melody: [[f32; 4]; 4] = [
        [440.0, 523.25, 659.25, 587.33],
        [440.0, 392.0, 349.23, 392.0],
        [523.25, 587.33, 659.25, 783.99],
        [587.33, 523.25, 493.88, 392.0],
    ];
    for beat in 0..beats {
        let start = beat * beat_len;
        let in_measure = beat % BEATS_PER_MEASURE as usize;
        let chord = (beat / BEATS_PER_MEASURE as usize) % roots.len();
        let root = roots[chord];
        if in_measure.is_multiple_of(2) {
            add(
                &mut kit,
                start,
                kick(if in_measure == 0 { 0.9 } else { 0.7 }),
            );
        } else {
            let s = snare(&mut noise, 0.35);
            add(&mut kit, start, s.into_iter());
        }
        for half in 0..2 {
            let h = hat(&mut noise, if half == 1 { 0.22 } else { 0.12 });
            add(&mut buf, start + half * eighth, h.into_iter());
            let octave = if half == 1 && in_measure % 2 == 1 {
                2.0
            } else {
                1.0
            };
            add(
                &mut buf,
                start + half * eighth,
                note(root * octave, 0.3, 0.16, false),
            );
        }
        if beat >= BEATS_PER_MEASURE as usize * 4 || in_measure != 3 {
            add(
                &mut buf,
                start,
                note(melody[chord][in_measure], 0.5, 0.06, true),
            );
        }
    }
    (kit, buf)
}

/// A one-shot sound of the staff (staff-sounds FR-001..FR-005).
pub fn one_shot(sfx: Sfx) -> Vec<f32> {
    let mut noise = Noise(0x5eed_0001);
    match sfx {
        Sfx::Rim => (0..samples(0.07))
            .map(|n| {
                let t = seconds(n);
                ((TAU * 1700.0 * t).sin() * 0.7 + noise.next() * 0.3) * (-t * 70.0).exp() * 0.8
            })
            .collect(),
        Sfx::HiHat => hat(&mut noise, 0.45),
        Sfx::Kick => kick(1.0).collect(),
        Sfx::Snare => snare(&mut noise, 0.55),
        Sfx::TomHigh => tom(230.0, 160.0),
        Sfx::TomLow => tom(150.0, 100.0),
        Sfx::Thud => (0..samples(0.16))
            .map(|n| {
                let t = seconds(n);
                ((TAU * 70.0 * t).sin() * 0.8 + noise.next() * 0.1) * (-t * 28.0).exp() * 0.5
            })
            .collect(),
        Sfx::Crash => {
            let mut last = 0.0;
            (0..samples(1.2))
                .map(|n| {
                    let x = noise.next();
                    let high = x - last * 0.6;
                    last = x;
                    high * (-seconds(n) * 3.5).exp() * 0.3
                })
                .collect()
        }
        Sfx::Clang => (0..samples(0.5))
            .map(|n| {
                let t = seconds(n);
                [800.0, 1130.0, 1590.0, 2210.0]
                    .iter()
                    .map(|f| (TAU * f * t).sin())
                    .sum::<f32>()
                    * (-t * 9.0).exp()
                    * 0.18
            })
            .collect(),
        Sfx::Screech => sweep(&mut noise, 0.16, |t| 900.0 + 15_000.0 * t, 18.0, 0.0),
        Sfx::Crack => sweep(&mut noise, 0.12, |t| 300.0 - 1500.0 * t, 30.0, 0.5),
        Sfx::Rimshot => (0..samples(0.09))
            .map(|n| {
                let t = seconds(n);
                ((TAU * 2400.0 * t).sin() * 0.5
                    + (TAU * 330.0 * t).sin() * 0.3
                    + noise.next() * 0.2)
                    * (-t * 45.0).exp()
            })
            .collect(),
        Sfx::GhostSnare => snare(&mut noise, 0.2),
        Sfx::OpenHat => {
            let mut last = 0.0;
            (0..samples(0.35))
                .map(|n| {
                    let x = noise.next();
                    let high = x - last;
                    last = x;
                    high * (-seconds(n) * 9.0).exp() * 0.3
                })
                .collect()
        }
        Sfx::Choke => {
            let mut last = 0.0;
            (0..samples(0.12))
                .map(|n| {
                    let x = noise.next();
                    let high = x - last * 0.6;
                    last = x;
                    let t = seconds(n);
                    let env = if t < 0.08 {
                        1.0
                    } else {
                        (-(t - 0.08) * 80.0).exp()
                    };
                    high * env * 0.35
                })
                .collect()
        }
        Sfx::Whoosh => {
            let mut low = 0.0f32;
            (0..samples(0.3))
                .map(|n| {
                    let t = seconds(n);
                    low += (noise.next() - low) * 0.08;
                    low * (TAU * t / 0.6).sin() * 1.6
                })
                .collect()
        }
        Sfx::Clave => (0..samples(0.08))
            .map(|n| {
                let t = seconds(n);
                ((TAU * 2500.0 * t).sin() * 0.8 + (TAU * 1250.0 * t).sin() * 0.2)
                    * (-t * 60.0).exp()
                    * 0.7
            })
            .collect(),
        Sfx::Cowbell => (0..samples(0.3))
            .map(|n| {
                let t = seconds(n);
                let square = |f: f32| {
                    if (TAU * f * t).sin() >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    }
                };
                (square(540.0) + square(800.0)) * (-t * 14.0).exp() * 0.18
            })
            .collect(),
        Sfx::Squelch => sweep(
            &mut noise,
            0.22,
            |t| 140.0 + 60.0 * (TAU * 30.0 * t).sin(),
            12.0,
            0.5,
        ),
    }
}

fn samples(seconds: f32) -> usize {
    (seconds * SAMPLE_RATE as f32) as usize
}

/// A tom: a sine falling from `high` to `low` Hz.
fn tom(high: f32, low: f32) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..samples(0.3))
        .map(|n| {
            let t = seconds(n);
            let freq = low + (high - low) * (-t * 20.0).exp();
            phase += TAU * freq / SAMPLE_RATE as f32;
            phase.sin() * (-t * 10.0).exp() * 0.8
        })
        .collect()
}

/// A square wave following `freq` over time, mixed with `grit` of noise.
fn sweep(
    noise: &mut Noise,
    len: f32,
    freq: impl Fn(f32) -> f32,
    decay: f32,
    grit: f32,
) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..samples(len))
        .map(|n| {
            let t = seconds(n);
            phase += TAU * freq(t) / SAMPLE_RATE as f32;
            let tone = if phase.sin() >= 0.0 { 1.0 } else { -1.0 };
            (tone * (1.0 - grit) + noise.next() * grit) * (-t * decay).exp() * 0.35
        })
        .collect()
}

/// One measure of clicks at `bpm`, the downbeat higher (beat-and-timing FR-011).
pub fn click(bpm: u32) -> Vec<f32> {
    let beat_len = beat_samples(bpm);
    let beats = BEATS_PER_MEASURE as usize;
    let mut buf = vec![0.0f32; beats * beat_len];
    for beat in 0..beats {
        let freq = if beat == 0 { 1760.0 } else { 1320.0 };
        let len = (0.03 * SAMPLE_RATE as f32) as usize;
        add(
            &mut buf,
            beat * beat_len,
            (0..len).map(move |n| {
                let t = seconds(n);
                (TAU * freq * t).sin() * (-t * 120.0).exp() * 0.8
            }),
        );
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wrong-answer: restarting the song every frame, or never at a new
    /// tempo. Ruled-out-by: the same tempo keeps it, another or none
    /// starts one.
    #[test]
    fn the_song_starts_over_only_at_a_new_tempo() {
        assert!(song_playing([90, 90], 90));
        assert!(!song_playing([80, 80], 90));
        assert!(!song_playing([], 90));
    }

    #[test]
    fn a_beat_is_a_whole_number_of_samples_at_every_tempo() {
        assert_eq!(
            SONG_TEMPOS.map(beat_samples),
            [39_600, 34_650, 30_800, 27_720, 25_200, 23_100]
        );
        for bpm in SONG_TEMPOS {
            assert_eq!(SAMPLE_RATE * 60 % bpm, 0, "{bpm}");
            let exact = beat_samples(bpm) as f64 / f64::from(SAMPLE_RATE);
            assert!((exact - beat_seconds(bpm)).abs() < 1e-12, "{bpm}");
        }
    }

    #[test]
    fn the_song_and_click_are_whole_numbers_of_measures() {
        for bpm in SONG_TEMPOS {
            let song = song(bpm);
            assert_eq!(song.len(), 32 * beat_samples(bpm));
            assert!(song.iter().all(|s| s.abs() <= 1.0));
            assert_eq!(click(bpm).len(), 4 * beat_samples(bpm));
            assert!((song_seconds(bpm) - 32.0 * beat_seconds(bpm)).abs() < 1e-9);
            assert!((click_seconds(bpm) - 4.0 * beat_seconds(bpm)).abs() < 1e-9);
        }
    }

    #[test]
    fn the_kit_and_band_are_the_song_in_two_parts() {
        for bpm in TEMPOS {
            let (kit, band) = song_parts(bpm);
            assert_eq!(kit.len(), band.len());
            assert_eq!(kit.len(), song(bpm).len());
            assert!(kit.iter().any(|s| *s != 0.0) && band.iter().any(|s| *s != 0.0));
        }
        let (k, b) = (kit(80), band(80));
        assert!(k.iter().chain(&b).all(|s| s.abs() <= 1.0));
    }

    #[test]
    fn every_one_shot_is_short_distinct_and_in_range() {
        let shots: Vec<Vec<f32>> = Sfx::ALL.iter().map(|&s| one_shot(s)).collect();
        for (sfx, shot) in Sfx::ALL.iter().zip(&shots) {
            assert!(!shot.is_empty(), "{sfx:?}");
            assert!(shot.len() <= samples(1.2), "{sfx:?}");
            assert!(shot.iter().all(|s| s.abs() <= 1.0), "{sfx:?}");
        }
        for i in 0..shots.len() {
            for j in i + 1..shots.len() {
                assert_ne!(shots[i], shots[j], "{:?} {:?}", Sfx::ALL[i], Sfx::ALL[j]);
            }
        }
    }

    #[test]
    fn every_beat_starts_with_its_onset() {
        // The sample right after each beat's start is louder than the quiet
        // just before it, so the beat is where the ear hears it. The kit
        // carries every beat on its own.
        let bpm = 80;
        let song = kit(bpm);
        for beat in 1..32 {
            let start = beat * beat_samples(bpm);
            let before: f32 = song[start - 200..start - 50].iter().map(|s| s.abs()).sum();
            let after: f32 = song[start..start + 150].iter().map(|s| s.abs()).sum();
            assert!(after > before, "beat {beat}");
        }
    }

    #[test]
    fn wav_header_describes_the_data() {
        let bytes = wav(&[0.0, 0.5, -0.5]);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 6);
        assert_eq!(bytes.len(), 44 + 6);
    }
}
