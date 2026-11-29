//! The demo song and the calibration click, synthesised at startup as WAV
//! data (procedural-placeholder-assets). Every beat's first sample is its
//! onset, so song time and the beat grid agree exactly.

use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::prelude::*;
use crypt_core::content::{BEAT_SECONDS, BEATS_PER_MEASURE};

use crate::conductor::Music;
use crate::run::AppState;

pub const SAMPLE_RATE: u32 = 44_100;
/// Samples per beat at 90 BPM: exactly 29 400.
pub const BEAT_SAMPLES: usize = (SAMPLE_RATE as f64 * BEAT_SECONDS + 0.5) as usize;
/// The song loops every eight measures (beat-and-timing FR-004).
pub const SONG_MEASURES: u32 = 8;

pub fn song_seconds() -> f64 {
    f64::from(SONG_MEASURES * BEATS_PER_MEASURE) * BEAT_SECONDS
}

/// The click loops every measure.
pub fn click_seconds() -> f64 {
    f64::from(BEATS_PER_MEASURE) * BEAT_SECONDS
}

#[derive(Resource)]
pub struct Tracks {
    pub song: Handle<AudioSource>,
    pub click: Handle<AudioSource>,
}

pub struct SynthPlugin;

impl Plugin for SynthPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, synthesise)
            .add_systems(OnEnter(AppState::Run), play_song)
            .add_systems(OnEnter(AppState::Calibration), play_click);
    }
}

fn play_song(mut commands: Commands, tracks: Res<Tracks>) {
    commands.spawn((
        AudioPlayer(tracks.song.clone()),
        PlaybackSettings::LOOP,
        Music,
        DespawnOnExit(AppState::Run),
    ));
}

fn play_click(mut commands: Commands, tracks: Res<Tracks>) {
    commands.spawn((
        AudioPlayer(tracks.click.clone()),
        PlaybackSettings::LOOP,
        Music,
        DespawnOnExit(AppState::Calibration),
    ));
}

fn synthesise(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let song = sources.add(AudioSource {
        bytes: Arc::from(wav(&song())),
    });
    let click = sources.add(AudioSource {
        bytes: Arc::from(wav(&click())),
    });
    commands.insert_resource(Tracks { song, click });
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

/// Eight measures in A minor: Am, F, C, G, twice.
pub fn song() -> Vec<f32> {
    let beats = (SONG_MEASURES * BEATS_PER_MEASURE) as usize;
    let mut buf = vec![0.0f32; beats * BEAT_SAMPLES];
    let mut noise = Noise(0x1234_5678);
    let eighth = BEAT_SAMPLES / 2;
    let roots = [110.0, 87.31, 130.81, 98.0];
    // A minor pentatonic melody, one note per beat, per chord.
    let melody: [[f32; 4]; 4] = [
        [440.0, 523.25, 659.25, 587.33],
        [440.0, 392.0, 349.23, 392.0],
        [523.25, 587.33, 659.25, 783.99],
        [587.33, 523.25, 493.88, 392.0],
    ];
    for beat in 0..beats {
        let start = beat * BEAT_SAMPLES;
        let in_measure = beat % BEATS_PER_MEASURE as usize;
        let chord = (beat / BEATS_PER_MEASURE as usize) % roots.len();
        let root = roots[chord];
        if in_measure.is_multiple_of(2) {
            add(
                &mut buf,
                start,
                kick(if in_measure == 0 { 0.9 } else { 0.7 }),
            );
        } else {
            let s = snare(&mut noise, 0.35);
            add(&mut buf, start, s.into_iter());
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
    for s in &mut buf {
        *s = s.tanh() * 0.8;
    }
    buf
}

/// One measure of clicks, the downbeat higher (beat-and-timing FR-011).
pub fn click() -> Vec<f32> {
    let beats = BEATS_PER_MEASURE as usize;
    let mut buf = vec![0.0f32; beats * BEAT_SAMPLES];
    for beat in 0..beats {
        let freq = if beat == 0 { 1760.0 } else { 1320.0 };
        let len = (0.03 * SAMPLE_RATE as f32) as usize;
        add(
            &mut buf,
            beat * BEAT_SAMPLES,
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

    #[test]
    fn a_beat_is_a_whole_number_of_samples() {
        assert_eq!(BEAT_SAMPLES, 29_400);
        assert!((BEAT_SAMPLES as f64 / SAMPLE_RATE as f64 - BEAT_SECONDS).abs() < 1e-12);
    }

    #[test]
    fn the_song_is_a_whole_number_of_measures() {
        let song = song();
        assert_eq!(song.len(), 32 * BEAT_SAMPLES);
        assert!(song.iter().all(|s| s.abs() <= 1.0));
    }

    #[test]
    fn every_beat_starts_with_its_onset() {
        // The sample right after each beat's start is louder than the quiet
        // just before it, so the beat is where the ear hears it.
        let song = song();
        for beat in 1..32 {
            let start = beat * BEAT_SAMPLES;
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
