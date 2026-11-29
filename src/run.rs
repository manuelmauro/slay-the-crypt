//! A run: room 1 then room 2, each fought turn by turn, composing then
//! performing, with pause, victory and defeat (demo FR-003..FR-008).

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::audio::AudioSink;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use crypt_core::card::starter_deck;
use crypt_core::combat::{Combat, Grade, Judgement, NoteKey, Outcome, PlaceError, SLOTS, Side};
use crypt_core::content::{BEAT_SECONDS, PLAYER_MAX_HP, Room, run_rooms};
use crypt_core::encounter::{Encounter, Step};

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
    fn count(&mut self, judgement: Judgement) {
        match judgement {
            Judgement::Hit(Grade::Perfect) => self.perfect += 1,
            Judgement::Hit(Grade::Good) => self.good += 1,
            Judgement::Miss => self.miss += 1,
        }
    }
}

#[derive(Resource)]
pub struct RunState {
    rooms: [Room; 2],
    pub room: usize,
    pub encounter: Encounter,
    pub gold: u32,
    /// Turns taken in each finished room.
    pub room_turns: Vec<u32>,
    pub grades: Grades,
    pub result: Option<RunResult>,
    pub paused: bool,
    /// The slot the composing cursor is on, 1 to 8.
    pub cursor: u8,
    /// Why the last placement was refused, for the screen.
    pub notice: Option<&'static str>,
}

impl RunState {
    pub fn new(seed: u64) -> Self {
        let rooms = run_rooms();
        let encounter = start_room(&rooms[0], PLAYER_MAX_HP, seed);
        RunState {
            rooms,
            room: 0,
            encounter,
            gold: 0,
            room_turns: Vec::new(),
            grades: Grades::default(),
            result: None,
            paused: false,
            cursor: 1,
            notice: None,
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
fn start_room(room: &Room, hp: u32, seed: u64) -> Encounter {
    Encounter::start(Combat::new(room, starter_deck(), hp, seed), BEAT_SECONDS)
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

/// A room was cleared (combat FR-020).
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

fn begin_run(
    mut commands: Commands,
    mut conductor: ResMut<Conductor>,
    mut keys: ResMut<Messages<KeyboardInput>>,
) {
    // The key that started the run (Enter on a menu) must not reach the room.
    keys.clear();
    conductor.reset(crate::audio::song_seconds());
    commands.insert_resource(RunState::new(seed()));
}

/// What a key does while composing (combat FR-007..FR-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ComposeKey {
    /// Place the card in this hand slot at the cursor.
    Place(usize),
    Cursor(Side),
    /// Move the target of the card under the cursor.
    Target(Side),
    Remove,
    Perform,
}

fn compose_key(code: KeyCode) -> Option<ComposeKey> {
    let place = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ];
    if let Some(i) = place.iter().position(|&k| k == code) {
        return Some(ComposeKey::Place(i));
    }
    Some(match code {
        KeyCode::ArrowLeft => ComposeKey::Cursor(Side::Left),
        KeyCode::ArrowRight => ComposeKey::Cursor(Side::Right),
        KeyCode::ArrowUp => ComposeKey::Target(Side::Left),
        KeyCode::ArrowDown => ComposeKey::Target(Side::Right),
        KeyCode::Backspace | KeyCode::Delete => ComposeKey::Remove,
        KeyCode::Enter | KeyCode::NumpadEnter => ComposeKey::Perform,
        _ => return None,
    })
}

/// The judged keys of a performance (beat-and-timing FR-005).
fn perform_key(code: KeyCode) -> Option<NoteKey> {
    match code {
        KeyCode::KeyJ => Some(NoteKey::Hit),
        KeyCode::KeyF => Some(NoteKey::Parry),
        _ => None,
    }
}

pub fn refusal(error: PlaceError) -> &'static str {
    match error {
        PlaceError::NotComposing => "Not composing now",
        PlaceError::NoSuchCard => "That hand place is empty",
        PlaceError::OffStaff => "Too long to fit there",
        PlaceError::Overlaps => "Overlaps a placed card",
        PlaceError::OnEnemyNote => "A note would land on an enemy note",
        PlaceError::NotOnABeat => "Kick Drum must start on a beat",
    }
}

fn compose(run: &mut RunState, key: ComposeKey, now: f64) {
    let cursor = run.cursor;
    let Some(combat) = run.encounter.composing() else {
        return;
    };
    let mut notice = None;
    let mut move_to = cursor;
    match key {
        ComposeKey::Place(i) => match combat.place(i, cursor) {
            Ok(p) => {
                let card = combat.placements()[p].card;
                move_to = (cursor + card.length()).min(SLOTS);
            }
            Err(e) => notice = Some(refusal(e)),
        },
        ComposeKey::Cursor(Side::Left) => move_to = cursor.saturating_sub(1).max(1),
        ComposeKey::Cursor(Side::Right) => move_to = (cursor + 1).min(SLOTS),
        ComposeKey::Target(side) => {
            if let Some(p) = combat.placement_at(cursor) {
                combat.retarget(p, side);
            }
        }
        ComposeKey::Remove => {
            if let Some(p) = combat.placement_at(cursor) {
                move_to = combat.placements()[p].start;
                combat.unplace(p);
            }
        }
        ComposeKey::Perform => {
            run.encounter.perform(now);
            move_to = 1;
        }
    }
    run.cursor = move_to;
    run.notice = notice;
}

#[allow(clippy::too_many_arguments)]
fn play_room(
    mut messages: MessageReader<KeyboardInput>,
    mut run: ResMut<RunState>,
    mut conductor: ResMut<Conductor>,
    settings: Res<Settings>,
    sinks: Query<&AudioSink, With<Music>>,
    mut steps_out: MessageWriter<RoomStep>,
    mut cleared_out: MessageWriter<RoomCleared>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let now = settings.input_time(&conductor);
    let mut keys = Vec::new();
    for message in messages.read() {
        // Key repeats are never inputs (judge-input-at-frame-time).
        if message.repeat || message.state != ButtonState::Pressed {
            continue;
        }
        if message.key_code == KeyCode::Escape {
            // demo FR-008: pause, or resume with a count-in.
            run.paused = !run.paused;
            conductor.set_paused(run.paused);
            set_music_paused(&sinks, run.paused);
            keys.clear();
            if !run.paused {
                let resumed = conductor.song_time();
                run.encounter.resume(resumed);
            }
            continue;
        }
        if run.paused {
            continue;
        }
        if run.encounter.is_performing() {
            keys.extend(perform_key(message.key_code));
        } else if let Some(key) = compose_key(message.key_code) {
            compose(&mut run, key, now);
        }
    }
    if run.paused {
        return;
    }

    let room = run.room;
    let steps = run.encounter.update(now, &keys);
    for step in &steps {
        if let Step::Note {
            judgement: Some(j), ..
        } = step
        {
            run.grades.count(*j);
        }
    }
    for step in steps {
        steps_out.write(RoomStep { room, step });
    }

    match run.combat().outcome() {
        None => {}
        Some(Outcome::Cleared { gold }) => {
            let turns = run.combat().turn();
            let hp = run.hp();
            run.gold += gold;
            run.room_turns.push(turns);
            cleared_out.write(RoomCleared { room, gold });
            if run.room + 1 < run.rooms.len() {
                // demo FR-005: the next room starts composing at once.
                run.room += 1;
                run.encounter = start_room(run.current_room(), hp, seed());
                run.cursor = 1;
            } else {
                run.result = Some(RunResult::Victory);
                next_state.set(AppState::Results);
            }
        }
        Some(Outcome::Defeated) => {
            let turns = run.combat().turn();
            run.room_turns.push(turns);
            run.result = Some(RunResult::Defeat);
            next_state.set(AppState::Results);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conductor::ConductorPlugin;
    use bevy::input::InputPlugin;
    use bevy::state::app::StatesPlugin;
    use crypt_core::combat::Phase;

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

    fn press(app: &mut App, key_code: KeyCode) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: bevy::input::keyboard::Key::Space,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    fn at(app: &mut App, t: f64) {
        app.world_mut()
            .resource_mut::<Conductor>()
            .set_manual_time(t);
    }

    const DIGITS: [KeyCode; 5] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ];

    fn run(app: &App) -> &RunState {
        app.world().resource::<RunState>()
    }

    /// Places the first Stick Strike in hand on slot 1 and starts performing.
    /// Room 1's enemy notes are on slots 3 and 5, so slot 1 is always free.
    fn strike_on_one(app: &mut App) -> bool {
        let Some(i) = run(app)
            .combat()
            .hand()
            .iter()
            .position(|&c| c == Some(crypt_core::card::Card::StickStrike))
        else {
            return false;
        };
        press(app, DIGITS[i]);
        press(app, KeyCode::Enter);
        true
    }

    #[test]
    fn the_enter_that_starts_the_run_does_not_play_the_first_measure() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin, StatesPlugin))
            .insert_resource(Conductor::manual())
            .add_plugins((ConductorPlugin, RunPlugin));
        app.update();
        // The title screen's Enter, still in flight as the state changes.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Enter,
            logical_key: bevy::input::keyboard::Key::Enter,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Run);
        app.update();
        app.update();
        app.update();
        assert_eq!(run(&app).combat().phase(), Phase::Composing);
    }

    #[test]
    fn digits_place_cards_at_the_cursor_and_arrows_move_it() {
        let mut app = app();
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(run(&app).cursor, 2);
        press(&mut app, KeyCode::ArrowLeft);
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(run(&app).cursor, 1);
        // The hand is shuffled: press the key of a card that fits on slot 1.
        let fits = (0..5)
            .find(|&i| run(&app).combat().check_place(i, 1).is_ok())
            .expect("Stick Strike, Guard Roll, Kick Drum or Drum Fill");
        press(&mut app, DIGITS[fits]);
        let placed = run(&app).combat().placements().len();
        let hand = run(&app).combat().cards_in_hand().len();
        assert_eq!((placed, hand), (1, 4));
        assert!(run(&app).cursor > 1, "past the card");
        press(&mut app, KeyCode::ArrowLeft);
        while run(&app).combat().placement_at(run(&app).cursor).is_none() {
            press(&mut app, KeyCode::ArrowLeft);
        }
        press(&mut app, KeyCode::Backspace);
        assert_eq!(run(&app).combat().placements().len(), 0);
        assert_eq!(run(&app).combat().cards_in_hand().len(), 5);
    }

    #[test]
    fn a_refused_placement_says_why() {
        let mut app = app();
        // Slot 3 holds the Bat's Swoop.
        press(&mut app, KeyCode::ArrowRight);
        press(&mut app, KeyCode::ArrowRight);
        press(&mut app, KeyCode::Digit1);
        assert!(run(&app).notice.is_some());
        assert!(run(&app).combat().placements().is_empty());
    }

    #[test]
    fn enter_performs_and_j_on_time_plays_the_note() {
        let mut app = app();
        if !strike_on_one(&mut app) {
            return; // the shuffle dealt no Stick Strike
        }
        assert_eq!(run(&app).combat().phase(), Phase::Performing);
        let t1 = run(&app).encounter.slot_time(1);
        at(&mut app, t1 + 0.01);
        press(&mut app, KeyCode::KeyJ);
        assert_eq!(run(&app).grades.perfect, 1);
    }

    #[test]
    fn the_input_offset_shifts_judging() {
        let mut app = app();
        if !strike_on_one(&mut app) {
            return;
        }
        app.world_mut().resource_mut::<Settings>().input_offset = 0.06;
        let t1 = run(&app).encounter.slot_time(1);
        at(&mut app, t1 + 0.07);
        press(&mut app, KeyCode::KeyJ);
        assert_eq!(run(&app).grades.perfect, 1);
    }

    #[test]
    fn pausing_stops_notes_from_being_judged() {
        let mut app = app();
        press(&mut app, KeyCode::Enter);
        let t3 = run(&app).encounter.slot_time(3);
        press(&mut app, KeyCode::Escape);
        at(&mut app, t3 + 5.0);
        app.update();
        assert!(run(&app).paused);
        assert_eq!(run(&app).grades.miss, 0);
    }

    #[test]
    fn performing_nothing_until_defeat_ends_the_run() {
        let mut app = app();
        let mut t = 0.0;
        for _ in 0..200 {
            if run(&app).result.is_some() {
                break;
            }
            press(&mut app, KeyCode::Enter);
            t = run(&app).encounter.measure_end().max(t) + 0.01;
            at(&mut app, t);
            app.update();
        }
        assert_eq!(run(&app).result, Some(RunResult::Defeat));
        assert_eq!(run(&app).hp(), 0);
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Results
        );
    }
}
