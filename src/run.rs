//! A run: room 1 then room 2, with pause, victory and defeat (demo FR-003..FR-008).

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::audio::AudioSink;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use crypt_core::card::starter_deck;
use crypt_core::combat::{Action, BeatInput, Combat, Grade, Outcome, Side};
use crypt_core::content::{BEAT_SECONDS, PLAYER_MAX_HP, Room, run_rooms};
use crypt_core::encounter::{Encounter, Key, Step};

use crate::conductor::{Conductor, ConductorSet, Music, Settings, set_music_paused};

#[derive(States, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Title,
    Calibration,
    Run,
    Results,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunResult {
    Victory,
    Defeat,
}

/// Grade counts over the whole run (demo FR-006).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grades {
    pub perfect: u32,
    pub good: u32,
    pub miss: u32,
}

impl Grades {
    fn count(&mut self, input: BeatInput) {
        match input {
            BeatInput::Act {
                grade: Grade::Perfect,
                ..
            } => self.perfect += 1,
            BeatInput::Act {
                grade: Grade::Good, ..
            } => self.good += 1,
            BeatInput::Miss => self.miss += 1,
            BeatInput::Hold => {}
        }
    }
}

#[derive(Resource)]
pub struct RunState {
    rooms: [Room; 2],
    pub room: usize,
    pub encounter: Encounter,
    pub gold: u32,
    /// Beats taken in each finished room.
    pub room_beats: Vec<u32>,
    pub grades: Grades,
    pub result: Option<RunResult>,
    pub paused: bool,
}

impl RunState {
    pub fn new(seed: u64, now: f64) -> Self {
        let rooms = run_rooms();
        let encounter = start_room(&rooms[0], PLAYER_MAX_HP, seed, now);
        RunState {
            rooms,
            room: 0,
            encounter,
            gold: 0,
            room_beats: Vec::new(),
            grades: Grades::default(),
            result: None,
            paused: false,
        }
    }

    pub fn current_room(&self) -> &Room {
        &self.rooms[self.room]
    }

    pub fn room_at(&self, room: usize) -> &Room {
        &self.rooms[room]
    }

    pub fn combat(&self) -> &Combat {
        self.encounter.combat()
    }

    /// HP left: the current fight's (demo FR-004 carries it between rooms).
    pub fn hp(&self) -> u32 {
        self.combat().player().hp
    }
}

/// demo FR-004: a fresh, shuffled deck each room; Groove and block start over.
fn start_room(room: &Room, hp: u32, seed: u64, now: f64) -> Encounter {
    let combat = Combat::new(room, starter_deck(), hp, seed);
    Encounter::start(combat, BEAT_SECONDS, now)
}

fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// A resolved step, for presentation.
#[derive(Message, Clone, Debug)]
pub struct RoomStep {
    pub room: usize,
    pub step: Step,
}

/// A room was cleared (combat FR-013).
#[derive(Message, Clone, Copy, Debug)]
pub struct RoomCleared {
    pub room: usize,
    pub gold: u32,
}

pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_message::<RoomStep>()
            .add_message::<RoomCleared>()
            .add_systems(OnEnter(AppState::Run), begin_run)
            .add_systems(
                PreUpdate,
                play_room
                    .after(ConductorSet)
                    .run_if(in_state(AppState::Run)),
            );
    }
}

fn begin_run(mut commands: Commands, mut conductor: ResMut<Conductor>) {
    conductor.reset(crate::audio::song_seconds());
    commands.insert_resource(RunState::new(seed(), conductor.song_time()));
}

fn side(code: KeyCode) -> Option<Side> {
    match code {
        KeyCode::ArrowLeft => Some(Side::Left),
        KeyCode::ArrowRight => Some(Side::Right),
        _ => None,
    }
}

const SLOT_KEYS: [KeyCode; 4] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
];

fn slot(code: KeyCode) -> Option<usize> {
    match code {
        KeyCode::Digit1 | KeyCode::Numpad1 => Some(0),
        KeyCode::Digit2 | KeyCode::Numpad2 => Some(1),
        KeyCode::Digit3 | KeyCode::Numpad3 => Some(2),
        KeyCode::Digit4 | KeyCode::Numpad4 => Some(3),
        _ => None,
    }
}

/// Maps a key message to an encounter key. Key repeats are never inputs
/// (judge-input-at-frame-time).
fn map_key(message: &KeyboardInput) -> Option<Key> {
    if message.repeat {
        return None;
    }
    match message.state {
        ButtonState::Pressed => {
            if let Some(s) = slot(message.key_code) {
                Some(Key::Press(Action::Slot(s)))
            } else if let Some(side) = side(message.key_code) {
                Some(Key::Target(side))
            } else if message.key_code == KeyCode::Space {
                Some(Key::Press(Action::Space))
            } else {
                None
            }
        }
        ButtonState::Released => slot(message.key_code).map(Key::Release),
    }
}

#[allow(clippy::too_many_arguments)]
fn play_room(
    mut messages: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<RunState>,
    mut conductor: ResMut<Conductor>,
    settings: Res<Settings>,
    sinks: Query<&AudioSink, With<Music>>,
    mut steps_out: MessageWriter<RoomStep>,
    mut cleared_out: MessageWriter<RoomCleared>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let mut keys = Vec::new();
    for message in messages.read() {
        if message.key_code == KeyCode::Escape && message.state == ButtonState::Pressed {
            // demo FR-008: pause, or resume with a count-in.
            run.paused = !run.paused;
            conductor.set_paused(run.paused);
            set_music_paused(&sinks, run.paused);
            keys.clear();
            if !run.paused {
                let now = conductor.song_time();
                let steps = run.encounter.resume(now, |s| {
                    held.pressed(SLOT_KEYS[s]) || held.pressed(numpad(s))
                });
                emit(&run, steps, &mut steps_out);
            }
            continue;
        }
        if run.paused {
            continue;
        }
        keys.extend(map_key(message));
    }
    if run.paused {
        return;
    }

    let now = settings.input_time(&conductor);
    let room = run.room;
    let steps = run.encounter.update(now, &keys);
    for step in &steps {
        if let Step::Beat { input, .. } = step {
            run.grades.count(*input);
        }
    }
    for step in steps {
        steps_out.write(RoomStep { room, step });
    }

    match run.combat().outcome() {
        None => {}
        Some(Outcome::Cleared { gold }) => {
            let beats = run.combat().beat();
            let hp = run.hp();
            run.gold += gold;
            run.room_beats.push(beats);
            cleared_out.write(RoomCleared { room, gold });
            if run.room + 1 < run.rooms.len() {
                // demo FR-005: the next room counts in on the music.
                run.room += 1;
                let encounter = start_room(run.current_room(), hp, seed(), conductor.song_time());
                run.encounter = encounter;
            } else {
                run.result = Some(RunResult::Victory);
                next_state.set(AppState::Results);
            }
        }
        Some(Outcome::Defeated) => {
            let beats = run.combat().beat();
            run.room_beats.push(beats);
            run.result = Some(RunResult::Defeat);
            next_state.set(AppState::Results);
        }
    }
}

fn numpad(slot: usize) -> KeyCode {
    [
        KeyCode::Numpad1,
        KeyCode::Numpad2,
        KeyCode::Numpad3,
        KeyCode::Numpad4,
    ][slot]
}

fn emit(run: &RunState, steps: Vec<Step>, out: &mut MessageWriter<RoomStep>) {
    for step in steps {
        out.write(RoomStep {
            room: run.room,
            step,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conductor::ConductorPlugin;
    use bevy::input::InputPlugin;
    use bevy::state::app::StatesPlugin;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin, StatesPlugin))
            .insert_resource(Conductor::manual())
            .add_plugins((ConductorPlugin, RunPlugin));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Run);
        app.update();
        app
    }

    fn press(app: &mut App, key_code: KeyCode, state: ButtonState) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: bevy::input::keyboard::Key::Space,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    fn at(app: &mut App, t: f64) {
        app.world_mut()
            .resource_mut::<Conductor>()
            .set_manual_time(t);
    }

    #[test]
    fn a_key_press_on_the_beat_resolves_it_through_the_app() {
        let mut app = app();
        let t1 = app.world().resource::<RunState>().encounter.beat_time(1);
        at(&mut app, t1 + 0.01);
        press(&mut app, KeyCode::Space, ButtonState::Pressed);
        app.update();
        let run = app.world().resource::<RunState>();
        assert_eq!(run.encounter.next_beat(), 2);
        assert_eq!(run.grades.perfect, 1);
        assert_eq!(run.combat().beat(), 1);
    }

    #[test]
    fn the_input_offset_shifts_judging() {
        let mut app = app();
        app.world_mut().resource_mut::<Settings>().input_offset = 0.06;
        let t1 = app.world().resource::<RunState>().encounter.beat_time(1);
        // 70 ms late in song time is 10 ms late once calibrated.
        at(&mut app, t1 + 0.07);
        press(&mut app, KeyCode::Space, ButtonState::Pressed);
        app.update();
        assert_eq!(app.world().resource::<RunState>().grades.perfect, 1);
    }

    #[test]
    fn pausing_stops_beats_from_resolving() {
        let mut app = app();
        let t1 = app.world().resource::<RunState>().encounter.beat_time(1);
        press(&mut app, KeyCode::Escape, ButtonState::Pressed);
        app.update();
        at(&mut app, t1 + 5.0);
        app.update();
        let run = app.world().resource::<RunState>();
        assert!(run.paused);
        assert_eq!(run.encounter.next_beat(), 1);
        assert_eq!(run.grades.miss, 0);
    }

    #[test]
    fn arrow_keys_move_the_target() {
        let mut app = app();
        press(&mut app, KeyCode::ArrowRight, ButtonState::Pressed);
        app.update();
        let combat = app.world().resource::<RunState>().combat();
        assert_eq!(combat.target(), Some(combat.enemies()[1].id));
    }

    #[test]
    fn a_digit_on_the_beat_plays_that_slot() {
        let mut app = app();
        let t1 = app.world().resource::<RunState>().encounter.beat_time(1);
        let card = app.world().resource::<RunState>().combat().hand()[2];
        at(&mut app, t1);
        press(&mut app, KeyCode::Digit3, ButtonState::Pressed);
        app.update();
        let combat = app.world().resource::<RunState>().combat();
        assert_eq!(combat.beat(), 1);
        // The card left the hand unless it began a charge.
        if card != Some(crypt_core::card::Card::SnareRoll) {
            assert_eq!(combat.discard_pile(), 1);
        } else {
            assert!(combat.charge().is_some());
        }
    }

    #[test]
    fn missing_every_beat_until_defeat_ends_the_run() {
        let mut app = app();
        // Long enough for the enemies to win against a player who does nothing.
        for beat in 1..400 {
            let t = app.world().resource::<RunState>().encounter.beat_time(beat);
            at(&mut app, t + 0.2);
            app.update();
            if app.world().resource::<RunState>().result.is_some() {
                break;
            }
        }
        let run = app.world().resource::<RunState>();
        assert_eq!(run.result, Some(RunResult::Defeat));
        assert_eq!(run.hp(), 0);
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Results
        );
    }
}
