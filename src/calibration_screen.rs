//! The calibration screen (beat-and-timing FR-011, FR-012).

use bevy::prelude::*;
use crypt_core::calibration::{Attempt, PRESSES};
use crypt_core::content::BEATS_PER_MEASURE;

use crate::audio::click_seconds;
use crate::conductor::{Conductor, Settings};
use crate::input::Buttons;
use crate::run::AppState;
use crate::ui::{self, palette};

pub struct CalibrationPlugin;

impl Plugin for CalibrationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Calibration), enter)
            .add_systems(
                Update,
                (calibrate, draw)
                    .chain()
                    .run_if(in_state(AppState::Calibration)),
            );
    }
}

/// The largest visual offset, in seconds (beat-and-timing FR-012).
const MAX_VISUAL: f64 = 0.100;
const VISUAL_STEP: f64 = 0.005;

enum Phase {
    Input(Attempt),
    Proposal(Option<f64>),
    Visual,
}

#[derive(Resource)]
struct Calibration {
    phase: Phase,
}

#[derive(Component)]
struct Heading;
#[derive(Component)]
struct Detail;
#[derive(Component)]
struct Marker;

fn enter(mut commands: Commands, mut conductor: ResMut<Conductor>, settings: Res<Settings>) {
    conductor.reset(click_seconds(settings.tempo));
    commands.insert_resource(Calibration {
        phase: Phase::Input(Attempt::new(settings.beat_seconds(), 0)),
    });
    commands
        .spawn((ui::centred_screen(), DespawnOnExit(AppState::Calibration)))
        .with_children(|s| {
            s.spawn(ui::text("CALIBRATION", 48.0, palette::GOLD));
            s.spawn((ui::text("", 26.0, palette::TEXT), Heading));
            s.spawn((
                Node {
                    width: Val::Px(90.0),
                    height: Val::Px(90.0),
                    margin: UiRect::vertical(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(palette::DIM),
                Marker,
            ));
            s.spawn((ui::text("", 20.0, palette::SUBTLE), Detail));
            s.spawn(ui::text(
                "Esc (B) returns to the title",
                14.0,
                palette::SUBTLE,
            ));
        });
}

/// The first song beat of the next whole measure after `now`.
fn next_measure(now: f64, beat_seconds: f64) -> i64 {
    let beat = (now / beat_seconds).ceil() as i64 + 1;
    let m = i64::from(BEATS_PER_MEASURE);
    (beat + m - 1) / m * m
}

fn calibrate(
    keys: Buttons,
    conductor: Res<Conductor>,
    mut settings: ResMut<Settings>,
    mut cal: ResMut<Calibration>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppState::Title);
        return;
    }
    let now = conductor.song_time();
    match &mut cal.phase {
        Phase::Input(attempt) => {
            if keys.just_pressed(KeyCode::Space) {
                attempt.press(now);
            }
            if attempt.is_finished(now) {
                let proposal = attempt.proposal();
                cal.phase = Phase::Proposal(proposal);
            }
        }
        Phase::Proposal(proposal) => {
            if keys.just_pressed(KeyCode::KeyR) {
                let beat = settings.beat_seconds();
                cal.phase = Phase::Input(Attempt::new(beat, next_measure(now, beat)));
            // Start, not A: A taps the clicks, and one tap too many must
            // not accept the offset.
            } else if keys.just_pressed_or(KeyCode::Enter, &[GamepadButton::Start])
                && let Some(offset) = *proposal
            {
                settings.input_offset = offset;
                cal.phase = Phase::Visual;
            }
        }
        Phase::Visual => {
            if keys.just_pressed(KeyCode::ArrowLeft) {
                settings.visual_offset = (settings.visual_offset - VISUAL_STEP).max(-MAX_VISUAL);
            }
            if keys.just_pressed(KeyCode::ArrowRight) {
                settings.visual_offset = (settings.visual_offset + VISUAL_STEP).min(MAX_VISUAL);
            }
            if keys.just_pressed(KeyCode::Enter) {
                next.set(AppState::Title);
            }
        }
    }
}

fn ms(seconds: f64) -> String {
    format!("{:+.0} ms", seconds * 1000.0)
}

fn draw(
    cal: Res<Calibration>,
    conductor: Res<Conductor>,
    settings: Res<Settings>,
    mut heading: Query<&mut Text, (With<Heading>, Without<Detail>)>,
    mut detail: Query<&mut Text, (With<Detail>, Without<Heading>)>,
    mut marker: Query<&mut BackgroundColor, With<Marker>>,
) {
    let now = conductor.song_time();
    let (h, d) = match &cal.phase {
        Phase::Input(attempt) => match attempt.count_in_number(now) {
            Some(n) => (
                format!("Get ready... {n}"),
                "Press Space (A) on each click after the count-in.".to_string(),
            ),
            None => (
                "Press Space (A) on every click".to_string(),
                format!("{} / {} presses", attempt.presses(), PRESSES),
            ),
        },
        Phase::Proposal(Some(offset)) => (
            format!("Your input offset: {}", ms(*offset)),
            "Enter (Start) to accept, R (X) to try again".to_string(),
        ),
        Phase::Proposal(None) => (
            "Not enough presses landed near the clicks".to_string(),
            "R (X) to try again".to_string(),
        ),
        Phase::Visual => (
            format!("Visual offset: {}", ms(settings.visual_offset)),
            format!(
                "Left/Right until the square flashes with the click. Enter (A) to finish.\nInput offset: {}",
                ms(settings.input_offset)
            ),
        ),
    };
    if let Ok(mut t) = heading.single_mut() {
        t.0 = h;
    }
    if let Ok(mut t) = detail.single_mut() {
        t.0 = d;
    }
    // The marker flashes on every beat, shifted by the visual offset.
    let visual = settings.visual_time(&conductor);
    let beat_seconds = settings.beat_seconds();
    let beat = (visual / beat_seconds).floor();
    let since = visual - beat * beat_seconds;
    let downbeat = (beat as i64).rem_euclid(i64::from(BEATS_PER_MEASURE)) == 0;
    if let Ok(mut bg) = marker.single_mut() {
        bg.0 = if since < 0.1 && visual >= 0.0 {
            if downbeat {
                palette::GOLD
            } else {
                palette::BLOCK
            }
        } else {
            palette::DIM
        };
    }
}
