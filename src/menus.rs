//! The title screen and the victory or defeat screen (demo FR-001, FR-006,
//! FR-007; onboarding FR-001, FR-002).

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode};

use crypt_core::card::{Card, Style};
use crypt_core::content::{TEMPO_STEP, TEMPOS};
use crypt_core::reward::deck_list;

use crate::conductor::Settings;
use crate::display;
use crate::guide_screen::{self, GuideSeen};
use crate::input::Buttons;
use crate::run::{AppState, RunResult, RunState};
use crate::ui::{self, palette};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Title), spawn_title)
            .add_systems(OnEnter(AppState::Results), spawn_results)
            .add_systems(
                Update,
                (
                    navigate_title.run_if(in_state(AppState::Title)),
                    navigate_results.run_if(in_state(AppState::Results)),
                    draw_menu,
                ),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Start,
    HowToPlay,
    Calibrate,
    Tempo,
    Display,
    Quit,
    Retry,
    Title,
}

impl Choice {
    fn label(self, settings: &Settings, mode: WindowMode) -> String {
        match self {
            Choice::Start => "Start".into(),
            Choice::HowToPlay => "How to Play".into(),
            Choice::Calibrate => "Calibrate".into(),
            Choice::Tempo => format!("Tempo: {} BPM, +{TEMPO_STEP} a room", settings.tempo),
            Choice::Display => format!("Display: {}", display::mode_name(mode)),
            Choice::Quit => "Quit".into(),
            Choice::Retry => "Retry".into(),
            Choice::Title => "Title".into(),
        }
    }
}

/// The next offered tempo up or down, stopping at the ends (demo FR-001).
fn step_tempo(tempo: u32, up: bool) -> u32 {
    let i = TEMPOS.iter().position(|&t| t == tempo).unwrap_or(0);
    let j = if up {
        (i + 1).min(TEMPOS.len() - 1)
    } else {
        i.saturating_sub(1)
    };
    TEMPOS[j]
}

/// Enter on Tempo cycles through the tempos, wrapping around.
fn cycle_tempo(tempo: u32) -> u32 {
    let i = TEMPOS.iter().position(|&t| t == tempo).unwrap_or(0);
    TEMPOS[(i + 1) % TEMPOS.len()]
}

#[derive(Resource)]
struct Menu {
    choices: Vec<Choice>,
    index: usize,
}

#[derive(Component)]
struct MenuItem(usize);

fn spawn_menu(parent: &mut ChildSpawnerCommands, choices: &[Choice]) {
    for (i, _) in choices.iter().enumerate() {
        parent.spawn((ui::text("", 30.0, palette::TEXT), MenuItem(i)));
    }
    parent.spawn(ui::text(
        "Up/Down to choose, Enter (A) to confirm, Left/Right for tempo, F11 fullscreen",
        14.0,
        palette::SUBTLE,
    ));
}

fn spawn_title(mut commands: Commands) {
    let choices = vec![
        Choice::Start,
        Choice::HowToPlay,
        Choice::Calibrate,
        Choice::Tempo,
        Choice::Display,
        Choice::Quit,
    ];
    commands
        .spawn((ui::centred_screen(), DespawnOnExit(AppState::Title)))
        .with_children(|s| {
            s.spawn(ui::text("SLAY THE CRYPT", 72.0, palette::GOLD));
            s.spawn(ui::text(
                "A rhythm deckbuilder demo. The beat is your energy.",
                20.0,
                palette::SUBTLE,
            ));
            s.spawn(Node {
                height: Val::Px(30.0),
                ..default()
            });
            spawn_menu(s, &choices);
        });
    commands.insert_resource(Menu { choices, index: 0 });
}

fn spawn_results(mut commands: Commands, run: Res<RunState>) {
    let victory = run.result == Some(RunResult::Victory);
    let choices = if victory {
        vec![Choice::Title]
    } else {
        vec![Choice::Retry, Choice::Title]
    };
    commands
        .spawn((ui::centred_screen(), DespawnOnExit(AppState::Results)))
        .with_children(|s| {
            s.spawn(ui::text(
                if victory { "VICTORY" } else { "DEFEAT" },
                72.0,
                if victory { palette::GOLD } else { palette::HP },
            ));
            for line in [
                turns_line(&run.room_turns),
                format!("HP remaining: {}", run.hp()),
                format!("Gold: {}", run.gold),
                format!(
                    "Perfect {}   Good {}   Miss {}",
                    run.grades.perfect, run.grades.good, run.grades.miss
                ),
            ] {
                s.spawn(ui::text(line, 24.0, palette::TEXT));
            }
            s.spawn(Node {
                height: Val::Px(8.0),
                ..default()
            });
            s.spawn(ui::text(
                format!("DECK ({} cards)", run.deck.len()),
                20.0,
                palette::GOLD,
            ));
            for line in deck_lines(&run.deck) {
                s.spawn(ui::text(line, 17.0, palette::SUBTLE));
            }
            s.spawn(Node {
                height: Val::Px(16.0),
                ..default()
            });
            spawn_menu(s, &choices);
        });
    commands.insert_resource(Menu { choices, index: 0 });
}

/// demo FR-006: the turns taken in each room reached, on one line.
fn turns_line(turns: &[u32]) -> String {
    let rooms = ["Room 1", "Room 2", "Room 3", "Boss"];
    let parts: Vec<String> = rooms
        .iter()
        .zip(turns)
        .map(|(room, t)| format!("{room}: {t}"))
        .collect();
    format!("Turns - {}", parts.join("   "))
}

/// card-rewards FR-007: one line per group of the deck, the starter cards
/// first, then each style's.
fn deck_lines(deck: &[Card]) -> Vec<String> {
    deck_list(deck)
        .into_iter()
        .map(|group| {
            let cards: Vec<String> = group
                .cards
                .iter()
                .map(|&(card, n)| match n {
                    1 => card.name().to_string(),
                    _ => format!("{} x{n}", card.name()),
                })
                .collect();
            let label = group.style.map_or("Basics", Style::name);
            format!("{label}: {}", cards.join(", "))
        })
        .collect()
}

/// Moves the selection; returns the confirmed choice, if any.
fn navigate(keys: &Buttons, menu: &mut Menu) -> Option<Choice> {
    let n = menu.choices.len();
    if keys.just_pressed(KeyCode::ArrowDown) {
        menu.index = (menu.index + 1) % n;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.index = (menu.index + n - 1) % n;
    }
    (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space))
        .then(|| menu.choices[menu.index])
}

fn confirm(
    choice: Choice,
    commands: &mut Commands,
    seen: &mut GuideSeen,
    next: &mut NextState<AppState>,
    exit: &mut MessageWriter<AppExit>,
) {
    match choice {
        // onboarding FR-002: the first Start of a session reads the guide.
        Choice::Start => match guide_screen::start(seen) {
            Some(guide) => {
                commands.insert_resource(guide);
                next.set(AppState::Guide);
            }
            None => next.set(AppState::Run),
        },
        Choice::HowToPlay => {
            commands.insert_resource(guide_screen::how_to_play(seen));
            next.set(AppState::Guide);
        }
        Choice::Retry => next.set(AppState::Run),
        Choice::Calibrate => next.set(AppState::Calibration),
        Choice::Tempo | Choice::Display => {}
        Choice::Title => next.set(AppState::Title),
        Choice::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn navigate_title(
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    mut commands: Commands,
    mut seen: ResMut<GuideSeen>,
    keys: Buttons,
    mut menu: ResMut<Menu>,
    mut settings: ResMut<Settings>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let on_tempo = menu.choices[menu.index] == Choice::Tempo;
    if on_tempo && keys.just_pressed(KeyCode::ArrowRight) {
        settings.tempo = step_tempo(settings.tempo, true);
    }
    if on_tempo && keys.just_pressed(KeyCode::ArrowLeft) {
        settings.tempo = step_tempo(settings.tempo, false);
    }
    match navigate(&keys, &mut menu) {
        Some(Choice::Tempo) => settings.tempo = cycle_tempo(settings.tempo),
        // demo FR-011.
        Some(Choice::Display) => {
            if let Ok(mut window) = window.single_mut() {
                display::toggle(&mut window);
            }
        }
        Some(choice) => confirm(choice, &mut commands, &mut seen, &mut next, &mut exit),
        None => {}
    }
}

fn navigate_results(
    mut commands: Commands,
    mut seen: ResMut<GuideSeen>,
    keys: Buttons,
    mut menu: ResMut<Menu>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(choice) = navigate(&keys, &mut menu) {
        confirm(choice, &mut commands, &mut seen, &mut next, &mut exit);
    }
}

fn draw_menu(
    menu: Option<Res<Menu>>,
    settings: Res<Settings>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut items: Query<(&MenuItem, &mut Text, &mut TextColor)>,
) {
    let Some(menu) = menu else {
        return;
    };
    let mode = window.single().map_or(WindowMode::Windowed, |w| w.mode);
    for (item, mut text, mut color) in &mut items {
        let Some(choice) = menu.choices.get(item.0) else {
            continue;
        };
        let selected = item.0 == menu.index;
        let label = if selected {
            format!("> {} <", choice.label(&settings, mode))
        } else {
            choice.label(&settings, mode)
        };
        if text.0 != label {
            text.0 = label;
        }
        color.0 = if selected {
            palette::GOLD
        } else {
            palette::TEXT
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tempo_steps_stop_at_the_ends_and_enter_wraps() {
        assert_eq!(step_tempo(80, true), 90);
        assert_eq!(step_tempo(90, true), 90);
        assert_eq!(step_tempo(80, false), 70);
        assert_eq!(step_tempo(70, false), 70);
        assert_eq!(cycle_tempo(80), 90);
        assert_eq!(cycle_tempo(90), 70);
    }

    #[test]
    fn turns_are_listed_for_the_rooms_reached() {
        assert_eq!(turns_line(&[3, 4]), "Turns - Room 1: 3   Room 2: 4");
        assert_eq!(
            turns_line(&[1, 2, 3, 9]),
            "Turns - Room 1: 1   Room 2: 2   Room 3: 3   Boss: 9"
        );
    }

    #[test]
    fn the_deck_is_listed_by_group() {
        use crypt_core::card::Card::*;
        let mut deck = crypt_core::card::starter_deck();
        deck.extend([Cowbell, Push, Cowbell]);
        assert_eq!(
            deck_lines(&deck),
            [
                "Basics: Stick Strike x4, Guard Roll x3, Kick Drum, Snare Roll, Drum Fill",
                "Syncopation: Push",
                "Control: Cowbell x2",
            ]
        );
    }

    #[test]
    fn the_tempo_choice_shows_the_tempo() {
        let settings = Settings::default();
        assert_eq!(
            Choice::Tempo.label(&settings, WindowMode::Windowed),
            "Tempo: 80 BPM, +10 a room"
        );
        assert_eq!(
            Choice::Display.label(&settings, WindowMode::Windowed),
            "Display: Window"
        );
    }
}
