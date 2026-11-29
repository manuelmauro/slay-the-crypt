//! A run: room 1 then room 2, each fought round by round, a preview then an
//! execution, with pause, victory and defeat (demo FR-003..FR-008).

use bevy::audio::AudioSink;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use crypt_core::card::starter_deck;
use crypt_core::combat::{Combat, Grade, HAND_SIZE, Judgement, Outcome};
use crypt_core::content::{PLAYER_MAX_HP, Room, run_rooms};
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
    /// Rounds taken in each finished room.
    pub room_rounds: Vec<u32>,
    pub grades: Grades,
    pub result: Option<RunResult>,
    pub paused: bool,
    /// Seconds per beat at the run's tempo (beat-and-timing FR-001).
    pub beat_seconds: f64,
    /// A room that has just ended, playing out its execution (demo FR-005).
    pub ending: Option<Ending>,
    /// The run's deck seed; later rooms derive theirs from it.
    pub seed: u64,
}

/// The rest of the execution after a room is cleared or lost (demo FR-005).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ending {
    pub outcome: Outcome,
    /// Song time (input time) at which the execution ends and the game moves on.
    pub at: f64,
}

impl RunState {
    pub fn new(seed: u64, beat_seconds: f64) -> Self {
        let rooms = run_rooms();
        let encounter = start_room(&rooms[0], PLAYER_MAX_HP, seed, beat_seconds, 0.0);
        RunState {
            rooms,
            room: 0,
            encounter,
            gold: 0,
            room_rounds: Vec::new(),
            grades: Grades::default(),
            result: None,
            paused: false,
            beat_seconds,
            ending: None,
            seed,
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

/// demo FR-004: a fresh, shuffled deck each room; Groove and block start
/// over. The first round starts on the song's next bar after `now`.
fn start_room(room: &Room, hp: u32, seed: u64, beat_seconds: f64, now: f64) -> Encounter {
    Encounter::start(
        Combat::new(room, starter_deck(), hp, seed),
        beat_seconds,
        now,
    )
}

/// A deck seed from how long the game has been running, to the nanosecond.
/// The system clock is not available in the browser, and this is just as
/// unpredictable: it depends on when the player pressed Start.
fn seed_from(time: &Time<Real>) -> u64 {
    time.elapsed().as_nanos() as u64
}

/// The seed of each later room, derived from the run's.
fn room_seed(run_seed: u64, room: usize) -> u64 {
    run_seed ^ (room as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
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
    settings: Res<Settings>,
    time: Res<Time<Real>>,
) {
    // The key that started the run (Enter on a menu) must not reach the room.
    keys.clear();
    conductor.reset(crate::audio::song_seconds(settings.tempo));
    let seed = seed_from(&time);
    info!("run started at {} BPM, seed {seed}", settings.tempo);
    commands.insert_resource(RunState::new(seed, settings.beat_seconds()));
}

/// What a key does in a room (beat-and-timing FR-005, combat FR-010).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoomKey {
    Judged(Key),
    /// Tab: cycle the focus.
    Focus,
}

/// The card keys, D, F, J and K, in hand place order (combat FR-005).
pub const CARD_KEYS: [KeyCode; HAND_SIZE] =
    [KeyCode::KeyD, KeyCode::KeyF, KeyCode::KeyJ, KeyCode::KeyK];

/// The card keys' names, as drawn on the cards.
pub const CARD_KEY_NAMES: [&str; HAND_SIZE] = ["D", "F", "J", "K"];

fn room_key(code: KeyCode) -> Option<RoomKey> {
    if let Some(i) = CARD_KEYS.iter().position(|&k| k == code) {
        return Some(RoomKey::Judged(Key::Card(i)));
    }
    match code {
        KeyCode::Space => Some(RoomKey::Judged(Key::Parry)),
        KeyCode::Tab => Some(RoomKey::Focus),
        _ => None,
    }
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
        debug!(
            "key {:?} at {now:.3} ({})",
            message.key_code,
            if run.paused {
                "paused"
            } else if run.encounter.in_preview(now) {
                "preview"
            } else {
                "execution"
            }
        );
        if message.key_code == KeyCode::Escape {
            // demo FR-008: pause, or resume from the round's preview.
            run.paused = !run.paused;
            conductor.set_paused(run.paused);
            set_music_paused(&sinks, run.paused);
            keys.clear();
            if run.paused {
                info!("paused at song time {:.3}", conductor.song_time());
            } else {
                let resumed = conductor.song_time();
                run.encounter.resume(resumed);
                info!(
                    "resumed at song time {resumed:.3}; the round restarts at {:.3}",
                    run.encounter.round_start()
                );
            }
            continue;
        }
        if run.paused {
            continue;
        }
        if run.ending.is_some() {
            debug!("{:?} ignored: the room is over", message.key_code);
            continue;
        }
        match room_key(message.key_code) {
            Some(RoomKey::Judged(key)) => keys.push(key),
            Some(RoomKey::Focus) => {
                let combat = run.encounter.combat_mut();
                combat.cycle_focus();
                debug!("targeting {:?}", combat.targeting());
            }
            None => debug!("{:?} does nothing in a room", message.key_code),
        }
    }
    if run.paused {
        return;
    }

    let room = run.room;
    let steps = run.encounter.update(now, &keys);
    for step in &steps {
        log_step(&run.encounter, step, now);
        if let Step::Slot {
            judgement: Some(j), ..
        } = step
        {
            run.grades.count(*j);
        }
    }
    for step in steps {
        steps_out.write(RoomStep { room, step });
    }

    // demo FR-005: when the room ends, its execution plays out first.
    if run.ending.is_none()
        && let Some(outcome) = run.combat().outcome()
    {
        let rounds = run.combat().round();
        let hp = run.hp();
        run.room_rounds.push(rounds);
        match outcome {
            Outcome::Cleared { gold } => {
                info!(
                    "room {} cleared in round {rounds} at {now:.3}: +{gold} gold, HP {hp}",
                    room + 1
                );
                run.gold += gold;
                cleared_out.write(RoomCleared { room, gold });
            }
            Outcome::Defeated => {
                info!(
                    "defeated in room {} in round {rounds} at {now:.3}",
                    room + 1
                )
            }
        }
        let at = run.encounter.round_end();
        run.ending = Some(Ending { outcome, at });
    }
    if let Some(ending) = run.ending
        && now >= ending.at
    {
        info!("moving on from room {} at {now:.3}", room + 1);
        run.ending = None;
        match ending.outcome {
            Outcome::Cleared { .. } if run.room + 1 < run.rooms.len() => {
                let hp = run.hp();
                run.room += 1;
                let seed = room_seed(run.seed, run.room);
                run.encounter = start_room(run.current_room(), hp, seed, run.beat_seconds, now);
            }
            Outcome::Cleared { .. } => {
                run.result = Some(RunResult::Victory);
                next_state.set(AppState::Results);
            }
            Outcome::Defeated => {
                run.result = Some(RunResult::Defeat);
                next_state.set(AppState::Results);
            }
        }
    }
}

/// One line per played or passed slot, with how far from its time it was
/// played, and one per round end.
fn log_step(encounter: &Encounter, step: &Step, now: f64) {
    match step {
        Step::Revealed { slot } => debug!("revealed slot {slot} at {now:.3}"),
        Step::Slot {
            slot,
            judgement,
            events,
        } => {
            let t = encounter.slot_time(*slot);
            let what = match judgement {
                Some(j) => format!("{j:?}"),
                None => "passed".to_string(),
            };
            info!(
                "slot {slot}: {what} at {now:.3}, {:+.0} ms from {t:.3}",
                (now - t) * 1000.0
            );
            for event in events {
                debug!("  {event:?}");
            }
        }
        Step::RoundEnd { events } => {
            info!("round ended at {now:.3}");
            for event in events {
                debug!("  {event:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conductor::ConductorPlugin;
    use bevy::input::InputPlugin;
    use bevy::state::app::StatesPlugin;
    use crypt_core::combat::Targeting;
    use crypt_core::enemy::EnemyId;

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

    fn key(app: &mut App, key_code: KeyCode) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: bevy::input::keyboard::Key::Space,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    fn press(app: &mut App, key_code: KeyCode) {
        key(app, key_code);
        app.update();
    }

    fn at(app: &mut App, t: f64) {
        app.world_mut()
            .resource_mut::<Conductor>()
            .set_manual_time(t);
    }

    fn run(app: &App) -> &RunState {
        app.world().resource::<RunState>()
    }

    #[test]
    fn the_enter_that_starts_the_run_is_not_judged() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin, StatesPlugin))
            .insert_resource(Conductor::manual())
            .add_plugins((ConductorPlugin, RunPlugin));
        app.update();
        key(&mut app, KeyCode::Space);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Run);
        app.update();
        app.update();
        assert_eq!(run(&app).grades, Grades::default());
        assert_eq!(run(&app).combat().round(), 1);
    }

    #[test]
    fn d_on_slot_1_fires_the_first_card() {
        // Room 1's notes are on 2, 4, 6 and 8, so slot 1 is open.
        let mut app = app();
        let t1 = run(&app).encounter.slot_time(1);
        at(&mut app, t1 + 0.01);
        press(&mut app, KeyCode::KeyD);
        assert_eq!(run(&app).grades.perfect, 1);
        assert!(run(&app).combat().play_at(1).is_some());
    }

    #[test]
    fn card_keys_do_nothing_during_the_preview() {
        let mut app = app();
        let early = run(&app).encounter.slot_time(1) - 1.0;
        at(&mut app, early);
        for code in CARD_KEYS {
            press(&mut app, code);
        }
        press(&mut app, KeyCode::Space);
        assert_eq!(run(&app).grades, Grades::default());
    }

    #[test]
    fn the_input_offset_shifts_judging() {
        let mut app = app();
        app.world_mut().resource_mut::<Settings>().input_offset = 0.06;
        let t1 = run(&app).encounter.slot_time(1);
        at(&mut app, t1 + 0.07);
        press(&mut app, KeyCode::KeyF);
        assert_eq!(run(&app).grades.perfect, 1);
    }

    #[test]
    fn space_parries_and_tab_cycles_the_focus() {
        let mut app = app();
        let t2 = run(&app).encounter.slot_time(2);
        at(&mut app, t2);
        press(&mut app, KeyCode::Space);
        assert_eq!(run(&app).grades.perfect, 1);
        press(&mut app, KeyCode::Tab);
        assert_eq!(run(&app).combat().targeting(), Targeting::Focus(EnemyId(0)));
    }

    #[test]
    fn pausing_stops_slots_from_being_judged() {
        let mut app = app();
        let t2 = run(&app).encounter.slot_time(2);
        press(&mut app, KeyCode::Escape);
        at(&mut app, t2 + 5.0);
        app.update();
        assert!(run(&app).paused);
        assert_eq!(run(&app).grades.miss, 0);
        // Resuming restarts the round on the next bar.
        press(&mut app, KeyCode::Escape);
        assert!(run(&app).encounter.round_start() >= t2 + 5.0);
    }

    #[test]
    fn playing_nothing_until_defeat_ends_the_run() {
        let mut app = app();
        for _ in 0..200 {
            // Just after slot 8's window, still inside the execution.
            let inside = run(&app).encounter.slot_time(8) + 0.11;
            at(&mut app, inside);
            app.update();
            if run(&app).ending.is_some() {
                break;
            }
            let end = run(&app).encounter.round_end() + 0.01;
            at(&mut app, end);
            app.update();
        }
        assert_eq!(run(&app).hp(), 0);
        // demo FR-005: the execution plays out before the defeat screen.
        let ending = run(&app).ending.expect("the room is ending");
        assert_eq!(ending.outcome, Outcome::Defeated);
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Run
        );
        press(&mut app, KeyCode::KeyD);
        assert!(run(&app).ending.is_some(), "keys do nothing meanwhile");
        at(&mut app, ending.at);
        app.update();
        app.update();
        assert_eq!(run(&app).result, Some(RunResult::Defeat));
        assert_eq!(run(&app).room_rounds.len(), 1);
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Results
        );
    }
}
