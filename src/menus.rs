//! The title screen and the victory or defeat screen (demo FR-001, FR-006, FR-007).

use bevy::app::AppExit;
use bevy::prelude::*;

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
    Calibrate,
    Quit,
    Retry,
    Title,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Choice::Start => "Start",
            Choice::Calibrate => "Calibrate",
            Choice::Quit => "Quit",
            Choice::Retry => "Retry",
            Choice::Title => "Title",
        }
    }
}

#[derive(Resource)]
struct Menu {
    choices: Vec<Choice>,
    index: usize,
}

#[derive(Component)]
struct MenuItem(usize);

fn spawn_menu(parent: &mut ChildSpawnerCommands, choices: &[Choice]) {
    for (i, c) in choices.iter().enumerate() {
        parent.spawn((ui::text(c.label(), 30.0, palette::TEXT), MenuItem(i)));
    }
    parent.spawn(ui::text(
        "Up/Down to choose, Enter to confirm",
        14.0,
        palette::SUBTLE,
    ));
}

fn spawn_title(mut commands: Commands) {
    let choices = vec![Choice::Start, Choice::Calibrate, Choice::Quit];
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
    let beats = |i: usize| {
        run.room_turns
            .get(i)
            .map_or("-".to_string(), |b| b.to_string())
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
                format!("Room 1: {} turns", beats(0)),
                format!("Room 2: {} turns", beats(1)),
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
                height: Val::Px(24.0),
                ..default()
            });
            spawn_menu(s, &choices);
        });
    commands.insert_resource(Menu { choices, index: 0 });
}

/// Moves the selection; returns the confirmed choice, if any.
fn navigate(keys: &ButtonInput<KeyCode>, menu: &mut Menu) -> Option<Choice> {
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

fn confirm(choice: Choice, next: &mut NextState<AppState>, exit: &mut MessageWriter<AppExit>) {
    match choice {
        Choice::Start | Choice::Retry => next.set(AppState::Run),
        Choice::Calibrate => next.set(AppState::Calibration),
        Choice::Title => next.set(AppState::Title),
        Choice::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

fn navigate_title(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(choice) = navigate(&keys, &mut menu) {
        confirm(choice, &mut next, &mut exit);
    }
}

fn navigate_results(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(choice) = navigate(&keys, &mut menu) {
        confirm(choice, &mut next, &mut exit);
    }
}

fn draw_menu(menu: Option<Res<Menu>>, mut items: Query<(&MenuItem, &mut Text, &mut TextColor)>) {
    let Some(menu) = menu else {
        return;
    };
    for (item, mut text, mut color) in &mut items {
        let Some(choice) = menu.choices.get(item.0) else {
            continue;
        };
        let selected = item.0 == menu.index;
        text.0 = if selected {
            format!("> {} <", choice.label())
        } else {
            choice.label().to_string()
        };
        color.0 = if selected {
            palette::GOLD
        } else {
            palette::TEXT
        };
    }
}
