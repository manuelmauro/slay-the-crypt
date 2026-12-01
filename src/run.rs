//! A run: three rooms then the boss, each fought turn by turn, composing
//! then performing, with card rewards between rooms, pause, victory and
//! defeat (demo FR-003..FR-008).

use bevy::audio::AudioSink;
use bevy::input::gamepad::GamepadButtonStateChangedEvent;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use crypt_core::card::{Card, CardColor, starter_deck};
use crypt_core::combat::{Combat, Grade, Judgement, NoteKey, Outcome, PlaceError, SLOTS, Side};
use crypt_core::content::{
    BEATS_PER_MEASURE, BEATS_PER_SLOT, PLAYER_MAX_HP, Room, STAFF_BEATS, beat_seconds, room_tempo,
    run_rooms,
};
use crypt_core::encounter::{Encounter, Step};
use crypt_core::reward::{offer, offer_seed};
use crypt_core::rng::SplitMix64;

use crate::audio::Kit;
use crate::conductor::{Conductor, ConductorSet, Music, Settings, set_music_paused};
use crate::input::{PARRY_BUTTONS, PARRY_KEY, Press, Presses, color_button, color_key};
use crate::sfx::{PlaySfx, audition_cues, step_cues};

#[derive(States, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Title,
    /// The How to Play guide (onboarding).
    Guide,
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
    rooms: [Room; 4],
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
    pub notice: Option<String>,
    /// The tempo the run started at, room 1's.
    pub start_tempo: u32,
    /// The current room's tempo: 10 BPM up each room.
    pub tempo: u32,
    /// Seconds per beat at the current room's tempo (beat-and-timing FR-001).
    pub beat_seconds: f64,
    /// The hand place a gamepad places from.
    pub hand_cursor: usize,
    /// The offered card a gamepad or the arrow keys take.
    pub reward_cursor: usize,
    /// Whether the last press came from a gamepad, so the screen names its
    /// buttons.
    pub pad: bool,
    /// A room that has just ended, playing out its measure (demo FR-005).
    pub ending: Option<Ending>,
    /// The run's deck seed; later rooms derive theirs from it.
    pub seed: u64,
    /// The composed measure playing once, unjudged (staff-sounds FR-008).
    pub audition: Option<Audition>,
    /// The run's deck (card-rewards FR-001).
    pub deck: Vec<Card>,
    /// The cards offered after a cleared room, until one is taken or the
    /// reward skipped (card-rewards FR-003, FR-004).
    pub reward: Option<[Card; 3]>,
}

/// An audition of the composed measure (staff-sounds FR-008, FR-009).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Audition {
    /// Song time of slot 1: the downbeat after Space was pressed.
    pub first: f64,
    /// The next slot to sound.
    next: u8,
}

impl Audition {
    /// An audition starting on the song's next downbeat after `now`.
    pub fn new(now: f64, beat: f64) -> Self {
        let m = i64::from(BEATS_PER_MEASURE);
        let first_beat = (now / beat - 1e-9).ceil() as i64;
        let downbeat = (first_beat + m - 1).div_euclid(m) * m;
        Audition {
            first: downbeat as f64 * beat,
            next: 1,
        }
    }

    /// Song time of `slot`: one quarter note per slot (beat-and-timing FR-002).
    pub fn slot_time(&self, slot: u8, beat: f64) -> f64 {
        self.first + f64::from(u32::from(slot - 1) * BEATS_PER_SLOT) * beat
    }

    /// Song time at which the measure ends.
    pub fn end(&self, beat: f64) -> f64 {
        self.first + f64::from(STAFF_BEATS) * beat
    }

    /// The slots whose time has come by `now`, each once.
    fn due(&mut self, now: f64, beat: f64) -> Vec<u8> {
        let mut slots = Vec::new();
        while self.next <= SLOTS && now >= self.slot_time(self.next, beat) - 1e-9 {
            slots.push(self.next);
            self.next += 1;
        }
        slots
    }
}

/// The rest of the measure after a room is cleared or lost (demo FR-005).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ending {
    pub outcome: Outcome,
    /// Song time (input time) at which the measure ends and the game moves on.
    pub at: f64,
}

impl RunState {
    pub fn new(seed: u64, tempo: u32) -> Self {
        let rooms = run_rooms();
        let deck = starter_deck();
        let beat_seconds = beat_seconds(tempo);
        let encounter = start_room(&rooms[0], &deck, PLAYER_MAX_HP, seed, beat_seconds);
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
            start_tempo: tempo,
            tempo,
            beat_seconds,
            hand_cursor: 0,
            reward_cursor: 0,
            pad: false,
            ending: None,
            seed,
            audition: None,
            deck,
            reward: None,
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

/// demo FR-004: the run's deck shuffled afresh each room (card-rewards
/// FR-001); Groove and block start over.
fn start_room(room: &Room, deck: &[Card], hp: u32, seed: u64, beat_seconds: f64) -> Encounter {
    Encounter::start(Combat::new(room, deck.to_vec(), hp, seed), beat_seconds)
}

/// card-rewards FR-004: takes the offered card at `choice`, or none, and
/// begins the next room.
fn take_reward(run: &mut RunState, choice: Option<usize>) {
    let Some(cards) = run.reward.take() else {
        return;
    };
    if let Some(card) = choice.and_then(|i| cards.get(i)) {
        info!("took {} into the deck", card.name());
        run.deck.push(*card);
    } else {
        info!("skipped the reward");
    }
    let hp = run.hp();
    run.room += 1;
    run.tempo = room_tempo(run.start_tempo, run.room);
    run.beat_seconds = beat_seconds(run.tempo);
    info!("room {} at {} BPM", run.room + 1, run.tempo);
    let seed = room_seed(run.seed, run.room);
    run.encounter = start_room(run.current_room(), &run.deck, hp, seed, run.beat_seconds);
    run.cursor = 1;
    run.hand_cursor = 0;
    run.notice = None;
}

/// What a press does on the reward screen (card-rewards FR-004).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RewardKey {
    Take(usize),
    TakeSelected,
    Select(Side),
    Skip,
}

fn reward_key(press: Press) -> Option<RewardKey> {
    use GamepadButton as B;
    Some(match press {
        Press::Key(KeyCode::Digit1) => RewardKey::Take(0),
        Press::Key(KeyCode::Digit2) => RewardKey::Take(1),
        Press::Key(KeyCode::Digit3) => RewardKey::Take(2),
        Press::Key(KeyCode::Enter | KeyCode::NumpadEnter) | Press::Pad(B::South) => {
            RewardKey::TakeSelected
        }
        Press::Key(KeyCode::ArrowLeft) | Press::Pad(B::DPadLeft) => RewardKey::Select(Side::Left),
        Press::Key(KeyCode::ArrowRight) | Press::Pad(B::DPadRight) => {
            RewardKey::Select(Side::Right)
        }
        Press::Key(KeyCode::Backspace | KeyCode::Delete) | Press::Pad(B::East) => RewardKey::Skip,
        _ => return None,
    })
}

fn reward(run: &mut RunState, key: RewardKey) {
    match key {
        RewardKey::Take(i) => take_reward(run, Some(i)),
        RewardKey::TakeSelected => take_reward(run, Some(run.reward_cursor)),
        RewardKey::Select(Side::Left) => run.reward_cursor = run.reward_cursor.saturating_sub(1),
        RewardKey::Select(Side::Right) => run.reward_cursor = (run.reward_cursor + 1).min(2),
        RewardKey::Skip => take_reward(run, None),
    }
}

/// The next hand place holding a card from `from` towards `side`, round the
/// hand; `from` itself if no other does.
fn next_card(hand: &[Option<Card>], from: usize, side: Side) -> usize {
    let n = hand.len();
    (1..n)
        .map(|k| match side {
            Side::Left => (from + n - k) % n,
            Side::Right => (from + k) % n,
        })
        .find(|&i| hand[i].is_some())
        .unwrap_or(from)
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

/// The song's two sinks: the band, which drives the clock, and the kit.
type SongParts = Or<(With<Music>, With<Kit>)>;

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
            .add_message::<PlaySfx>()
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
    mut buttons: ResMut<Messages<GamepadButtonStateChangedEvent>>,
    settings: Res<Settings>,
    time: Res<Time<Real>>,
) {
    // The key or button that started the run (Enter or A on a menu) must
    // not reach the room.
    keys.clear();
    buttons.clear();
    conductor.reset(crate::audio::song_seconds(settings.tempo));
    let seed = seed_from(&time);
    info!("run started at {} BPM, seed {seed}", settings.tempo);
    commands.insert_resource(RunState::new(seed, settings.tempo));
}

/// What a key does while composing (combat FR-007..FR-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ComposeKey {
    /// Place the card in this hand slot at the cursor.
    Place(usize),
    /// Place the card a gamepad has selected.
    PlaceSelected,
    /// Select another card in the hand, for a gamepad.
    Select(Side),
    Cursor(Side),
    /// Move the target of the card under the cursor.
    Target(Side),
    Remove,
    Perform,
    /// Space: play the measure once, unjudged (staff-sounds FR-008).
    Audition,
}

fn compose_key(press: Press) -> Option<ComposeKey> {
    use GamepadButton as B;
    let code = match press {
        Press::Key(code) => code,
        Press::Pad(button) => {
            return Some(match button {
                B::DPadLeft => ComposeKey::Cursor(Side::Left),
                B::DPadRight => ComposeKey::Cursor(Side::Right),
                B::DPadUp => ComposeKey::Target(Side::Left),
                B::DPadDown => ComposeKey::Target(Side::Right),
                B::LeftTrigger => ComposeKey::Select(Side::Left),
                B::RightTrigger => ComposeKey::Select(Side::Right),
                B::South => ComposeKey::PlaceSelected,
                B::East => ComposeKey::Remove,
                B::West => ComposeKey::Audition,
                B::North => ComposeKey::Perform,
                _ => return None,
            });
        }
    };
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
        KeyCode::Space => ComposeKey::Audition,
        _ => return None,
    })
}

/// The judged keys of a performance (beat-and-timing FR-005): one per card
/// colour, and parry.
fn perform_key(press: Press) -> Option<NoteKey> {
    if let Some(color) = CardColor::ALL
        .into_iter()
        .find(|&c| press == Press::Key(color_key(c)) || press == Press::Pad(color_button(c)))
    {
        return Some(NoteKey::Hit(color));
    }
    match press {
        Press::Key(PARRY_KEY) => Some(NoteKey::Parry),
        Press::Pad(b) if PARRY_BUTTONS.contains(&b) => Some(NoteKey::Parry),
        _ => None,
    }
}

/// Pauses or resumes: Escape, or Start on a gamepad (demo FR-008).
fn is_pause(press: Press) -> bool {
    matches!(
        press,
        Press::Key(KeyCode::Escape) | Press::Pad(GamepadButton::Start)
    )
}

/// Why `card` cannot go there, for the screen.
pub fn refusal(error: PlaceError, card: Option<Card>) -> String {
    let name = card.map_or("That card", Card::name);
    match error {
        PlaceError::NotComposing => "Not composing now".into(),
        PlaceError::NoSuchCard => "That hand place is empty".into(),
        PlaceError::OffStaff => "Too long to fit there".into(),
        PlaceError::Overlaps => "Overlaps a placed card".into(),
        PlaceError::OnEnemyNote => "A note would land on an enemy note".into(),
        PlaceError::NotOnABeat => format!("{name} must start on an odd beat"),
        PlaceError::NotOffBeat => format!("{name} goes on an even beat"),
        PlaceError::NotBeforeEnemyNote => format!("{name} goes right before an enemy note"),
        PlaceError::NotOnTheBackbeat => format!("{name} goes on beat 3 or 7"),
    }
}

fn compose(run: &mut RunState, key: ComposeKey, now: f64, song_time: f64) {
    // staff-sounds FR-009: Space again stops an audition; with none playing,
    // Space starts one.
    if key == ComposeKey::Audition {
        if run.audition.take().is_none() && run.encounter.composing().is_some() {
            let audition = Audition::new(song_time, run.beat_seconds);
            debug!("audition from {:.3}", audition.first);
            run.audition = Some(audition);
        }
        return;
    }
    let before = run.combat().placements().to_vec();
    let cursor = run.cursor;
    let mut hand_cursor = run.hand_cursor;
    let key = match key {
        ComposeKey::PlaceSelected => ComposeKey::Place(hand_cursor),
        key => key,
    };
    let Some(combat) = run.encounter.composing() else {
        return;
    };
    let mut notice = None;
    let mut move_to = cursor;
    match key {
        ComposeKey::Place(i) => match (combat.hand()[i], combat.place(i, cursor)) {
            (_, Ok(p)) => {
                let card = combat.placements()[p].card;
                debug!(
                    "placed {} from hand place {} on slot {cursor}",
                    card.name(),
                    i + 1
                );
                move_to = (cursor + card.length()).min(SLOTS);
                hand_cursor = next_card(combat.hand(), i, Side::Right);
            }
            (card, Err(e)) => {
                debug!(
                    "placing hand place {} on slot {cursor} refused: {e:?}",
                    i + 1
                );
                notice = Some(refusal(e, card));
            }
        },
        ComposeKey::Select(side) => hand_cursor = next_card(combat.hand(), hand_cursor, side),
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
                debug!("took back {}", combat.placements()[p].card.name());
                combat.unplace(p);
            }
        }
        ComposeKey::Audition | ComposeKey::PlaceSelected => unreachable!("handled above"),
        ComposeKey::Perform => {
            run.encounter.perform(now);
            let e = &run.encounter;
            info!(
                "perform turn {}: Enter at {now:.3}, slot 1 at {:.3}, measure ends {:.3}, {} notes",
                e.combat().turn(),
                e.slot_time(1),
                e.measure_end(),
                e.combat().notes().len()
            );
            move_to = 1;
            hand_cursor = 0;
        }
    }
    run.cursor = move_to;
    run.hand_cursor = hand_cursor;
    run.notice = notice;
    // staff-sounds FR-009: changing the staff, or performing, stops an audition.
    if key == ComposeKey::Perform || run.combat().placements() != before.as_slice() {
        run.audition = None;
    }
}

#[allow(clippy::too_many_arguments)]
fn play_room(
    mut presses: Presses,
    mut run: ResMut<RunState>,
    mut conductor: ResMut<Conductor>,
    settings: Res<Settings>,
    sinks: Query<&AudioSink, SongParts>,
    mut sfx_out: MessageWriter<PlaySfx>,
    mut steps_out: MessageWriter<RoomStep>,
    mut cleared_out: MessageWriter<RoomCleared>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let now = settings.input_time(&conductor);
    let mut keys = Vec::new();
    for press in presses.read() {
        if run.pad != press.is_pad() {
            run.pad = press.is_pad();
        }
        // card-rewards FR-004: on the reward screen only its keys work.
        if run.reward.is_some() {
            match reward_key(press) {
                Some(key) => reward(&mut run, key),
                None => debug!("{press:?} does nothing on the reward screen"),
            }
            continue;
        }
        let performing = run.encounter.is_performing();
        debug!(
            "{press:?} at {now:.3} ({})",
            if run.paused {
                "paused"
            } else if performing {
                "performing"
            } else {
                "composing"
            }
        );
        if is_pause(press) {
            // demo FR-008: pause, or resume with a count-in.
            run.paused = !run.paused;
            conductor.set_paused(run.paused);
            set_music_paused(sinks.iter(), run.paused);
            keys.clear();
            run.audition = None;
            if run.paused {
                info!("paused at song time {:.3}", conductor.song_time());
            } else {
                let resumed = conductor.song_time();
                run.encounter.resume(resumed);
                info!(
                    "resumed at song time {resumed:.3}; slot 1 now at {:.3}",
                    run.encounter.slot_time(1)
                );
            }
            continue;
        }
        if run.paused {
            continue;
        }
        if run.ending.is_some() {
            debug!("{press:?} ignored: the room is over");
            continue;
        }
        if performing {
            match perform_key(press) {
                Some(key) => keys.push(key),
                None => debug!("{press:?} does nothing while performing"),
            }
        } else if let Some(key) = compose_key(press) {
            compose(&mut run, key, now, conductor.song_time());
        }
    }
    if run.paused || run.reward.is_some() {
        return;
    }

    // staff-sounds FR-008: the audition sounds each slot on time, once.
    let song_time = conductor.song_time();
    let beat = run.beat_seconds;
    if let Some(mut audition) = run.audition {
        for slot in audition.due(song_time, beat) {
            sfx_out.write_batch(audition_cues(run.combat(), slot));
        }
        run.audition = (song_time < audition.end(beat)).then_some(audition);
    }

    let room = run.room;
    let steps = run.encounter.update(now, &keys);
    for step in &steps {
        log_step(&run.encounter, step, now);
        if let Step::Note {
            judgement: Some(j), ..
        } = step
        {
            run.grades.count(*j);
        }
    }
    for step in &steps {
        sfx_out.write_batch(step_cues(run.combat(), step));
    }
    for step in steps {
        steps_out.write(RoomStep { room, step });
    }

    // demo FR-005: when the room ends, its measure plays out first.
    if run.ending.is_none()
        && let Some(outcome) = run.combat().outcome()
    {
        let turns = run.combat().turn();
        let hp = run.hp();
        run.room_turns.push(turns);
        match outcome {
            Outcome::Cleared { gold } => {
                info!(
                    "room {} cleared on turn {turns} at {now:.3}: +{gold} gold, HP {hp}",
                    room + 1
                );
                run.gold += gold;
                cleared_out.write(RoomCleared { room, gold });
            }
            Outcome::Defeated => info!("defeated in room {} on turn {turns} at {now:.3}", room + 1),
        }
        // demo FR-005: a room that ends with its measure (a boss's call)
        // shows its banner for one more measure.
        let end = run.encounter.measure_end();
        let at = if now >= end - 1e-9 {
            end + f64::from(BEATS_PER_MEASURE) * run.beat_seconds
        } else {
            end
        };
        run.ending = Some(Ending { outcome, at });
    }
    if let Some(ending) = run.ending
        && now >= ending.at
    {
        info!("moving on from room {} at {now:.3}", room + 1);
        run.ending = None;
        match ending.outcome {
            Outcome::Cleared { .. } if run.room + 1 < run.rooms.len() => {
                // card-rewards FR-003: one card of each style.
                let cards = offer(&mut SplitMix64::new(offer_seed(run.seed, run.room)));
                info!("reward offered: {}", cards.map(Card::name).join(", "));
                run.reward = Some(cards);
                run.reward_cursor = 0;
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

/// One line per judged note, with how far from its slot it was played, and
/// one per measure end.
fn log_step(encounter: &Encounter, step: &Step, now: f64) {
    match step {
        Step::Note {
            slot,
            judgement,
            events,
        } => {
            let t = encounter.slot_time(*slot);
            let what = match judgement {
                Some(j) => format!("{j:?}"),
                None => "landed".to_string(),
            };
            info!(
                "slot {slot}: {what} at {now:.3}, {:+.0} ms from {t:.3}",
                (now - t) * 1000.0
            );
            for event in events {
                debug!("  {event:?}");
            }
        }
        Step::MeasureEnd { events } => {
            info!("measure ended at {now:.3}");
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
    use bevy::input::{ButtonState, InputPlugin};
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

    fn sfx_written(app: &App) -> Vec<PlaySfx> {
        let messages = app.world().resource::<Messages<PlaySfx>>();
        messages.iter_current_update_messages().copied().collect()
    }

    #[test]
    fn space_auditions_the_measure_and_changing_the_staff_stops_it() {
        let mut app = app();
        let fits = (0..5)
            .find(|&i| run(&app).combat().check_place(i, 1).is_ok())
            .expect("a card that fits on slot 1");
        press(&mut app, DIGITS[fits]);
        at(&mut app, 0.3);
        press(&mut app, KeyCode::Space);
        let audition = run(&app).audition.expect("auditioning");
        let beat = run(&app).beat_seconds;
        assert_eq!(audition.first, 4.0 * beat, "the next downbeat");
        // Slot 1 sounds on time, and nothing is judged.
        at(&mut app, audition.first);
        app.update();
        assert!(!sfx_written(&app).is_empty());
        assert_eq!(run(&app).grades, Grades::default());
        assert_eq!(run(&app).combat().phase(), Phase::Composing);
        // Moving the cursor keeps it; taking the card back stops it.
        press(&mut app, KeyCode::ArrowRight);
        assert!(run(&app).audition.is_some());
        while run(&app).combat().placement_at(run(&app).cursor).is_none() {
            press(&mut app, KeyCode::ArrowLeft);
        }
        assert!(run(&app).audition.is_some());
        press(&mut app, KeyCode::Backspace);
        assert!(run(&app).audition.is_none());
        // Space twice: started, then stopped.
        press(&mut app, KeyCode::Space);
        press(&mut app, KeyCode::Space);
        assert!(run(&app).audition.is_none());
        // It ends with its measure.
        press(&mut app, KeyCode::Space);
        let end = run(&app).audition.unwrap().end(beat);
        at(&mut app, end);
        app.update();
        assert!(run(&app).audition.is_none());
    }

    #[test]
    fn a_played_note_sounds_its_card() {
        let mut app = app();
        if !strike_on_one(&mut app) {
            return; // the shuffle dealt no Stick Strike
        }
        let t1 = run(&app).encounter.slot_time(1);
        at(&mut app, t1);
        press(&mut app, KeyCode::KeyJ);
        let sfx: Vec<_> = sfx_written(&app).iter().map(|c| c.sfx).collect();
        assert!(sfx.contains(&crate::sfx::Sfx::Rim), "{sfx:?}");
    }

    #[test]
    fn the_kit_steps_back_while_performing_or_auditioning() {
        let mut app = app();
        assert!(!crate::audio::kit_ducked(run(&app)));
        press(&mut app, KeyCode::Space);
        assert!(crate::audio::kit_ducked(run(&app)));
        press(&mut app, KeyCode::Space);
        press(&mut app, KeyCode::Enter);
        assert!(crate::audio::kit_ducked(run(&app)));
    }

    #[test]
    fn performing_nothing_until_defeat_ends_the_run() {
        let mut app = app();
        for _ in 0..200 {
            press(&mut app, KeyCode::Enter);
            // Just after slot 8's window, still inside the measure.
            let inside = run(&app).encounter.slot_time(8) + 0.11;
            at(&mut app, inside);
            app.update();
            if run(&app).ending.is_some() {
                break;
            }
            let end = run(&app).encounter.measure_end() + 0.01;
            at(&mut app, end);
            app.update();
        }
        assert_eq!(run(&app).hp(), 0);
        // demo FR-005: the measure plays out before the defeat screen.
        let ending = run(&app).ending.expect("the room is ending");
        assert_eq!(ending.outcome, Outcome::Defeated);
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Run
        );
        press(&mut app, KeyCode::Enter);
        assert!(run(&app).ending.is_some(), "keys do nothing meanwhile");
        at(&mut app, ending.at);
        app.update();
        app.update();
        assert_eq!(run(&app).result, Some(RunResult::Defeat));
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Results
        );
    }

    /// Clears the current room: a lone Slime winding up, and a Snare Roll
    /// played Perfect (8 damage), then waits for the measure to end.
    fn clear_room(app: &mut App) {
        use crypt_core::card::Card::SnareRoll;
        use crypt_core::enemy::EnemySpec;
        let room = Room {
            name: "test",
            base_gold: 10,
            enemies: vec![EnemySpec::slime(0)],
        };
        let beat = run(app).beat_seconds;
        app.world_mut().resource_mut::<RunState>().encounter =
            Encounter::start(Combat::with_draw_order(&room, vec![SnareRoll], 30), beat);
        press(app, KeyCode::Digit1);
        press(app, KeyCode::Enter);
        for slot in 1..=4 {
            let t = run(app).encounter.slot_time(slot);
            at(app, t);
            press(app, KeyCode::KeyJ);
        }
        let ending = run(app).ending.expect("the room is cleared");
        at(app, ending.at);
        app.update();
    }

    #[test]
    fn a_cleared_room_offers_one_card_of_each_style() {
        let mut app = app();
        clear_room(&mut app);
        let offered = run(&app).reward.expect("a reward is offered");
        let seed = run(&app).seed;
        assert_eq!(offered, offer(&mut SplitMix64::new(offer_seed(seed, 0))));
        assert_eq!(run(&app).room, 0, "the next room waits for the choice");
        // Other keys do nothing; Escape does not pause.
        for key in [KeyCode::Escape, KeyCode::Digit4, KeyCode::Space] {
            press(&mut app, key);
        }
        assert!(run(&app).reward.is_some());
        assert!(!run(&app).paused);
        assert_eq!(run(&app).deck.len(), 10);
    }

    #[test]
    fn taking_a_card_adds_it_to_the_deck_for_the_next_room() {
        let mut app = app();
        clear_room(&mut app);
        let offered = run(&app).reward.unwrap();
        press(&mut app, KeyCode::Digit2);
        let r = run(&app);
        assert_eq!(r.reward, None);
        assert_eq!(r.room, 1);
        assert_eq!(r.deck.len(), 11);
        assert_eq!(r.deck.last(), Some(&offered[1]));
        assert_eq!(r.combat().turn(), 1);
        let cards = r.combat().cards_in_hand().len() + r.combat().draw_pile();
        assert_eq!(cards, 11, "room 2 shuffles the run's deck");
    }

    #[test]
    fn the_arrows_choose_a_card_enter_takes_it_and_the_next_room_is_faster() {
        let mut app = app();
        let start = run(&app).tempo;
        clear_room(&mut app);
        let offered = run(&app).reward.unwrap();
        for _ in 0..3 {
            press(&mut app, KeyCode::ArrowRight);
        }
        assert_eq!(run(&app).reward_cursor, 2, "it stops at the last card");
        press(&mut app, KeyCode::Enter);
        let r = run(&app);
        assert_eq!((r.room, r.deck.last()), (1, Some(&offered[2])));
        assert_eq!(r.tempo, start + 10);
        assert_eq!(r.beat_seconds, 60.0 / f64::from(start + 10));
    }

    fn pad(app: &mut App, button: GamepadButton) {
        app.world_mut()
            .write_message(GamepadButtonStateChangedEvent::new(
                Entity::PLACEHOLDER,
                button,
                ButtonState::Pressed,
            ));
        app.update();
    }

    #[test]
    fn a_gamepad_picks_places_and_plays_a_card() {
        let mut app = app();
        let hand = run(&app).combat().hand().to_vec();
        let Some(i) = hand
            .iter()
            .position(|&c| c == Some(crypt_core::card::Card::StickStrike))
        else {
            return;
        };
        for _ in 0..i {
            pad(&mut app, GamepadButton::RightTrigger);
        }
        assert_eq!(run(&app).hand_cursor, i);
        assert!(run(&app).pad, "the screen now names gamepad buttons");
        pad(&mut app, GamepadButton::South);
        assert_eq!(run(&app).combat().placements().len(), 1);
        assert_ne!(
            run(&app).hand_cursor,
            i,
            "the selection moves off the empty place"
        );
        pad(&mut app, GamepadButton::North);
        assert!(run(&app).encounter.is_performing());
        let t = run(&app).encounter.slot_time(1);
        at(&mut app, t);
        // Stick Strike is red: B on an Xbox pad.
        pad(&mut app, GamepadButton::East);
        assert_eq!(run(&app).grades.perfect, 1);
    }

    /// Wrong-answer: a missing arm, or one press doing another's job.
    /// Ruled-out-by: every reward, compose and perform press, mapped.
    #[test]
    fn every_key_and_button_does_its_job() {
        use GamepadButton as B;
        use Press::{Key, Pad};
        for (press, key) in [
            (Key(KeyCode::Digit1), RewardKey::Take(0)),
            (Key(KeyCode::Digit2), RewardKey::Take(1)),
            (Key(KeyCode::Digit3), RewardKey::Take(2)),
            (Key(KeyCode::Enter), RewardKey::TakeSelected),
            (Pad(B::South), RewardKey::TakeSelected),
            (Key(KeyCode::ArrowLeft), RewardKey::Select(Side::Left)),
            (Pad(B::DPadLeft), RewardKey::Select(Side::Left)),
            (Key(KeyCode::ArrowRight), RewardKey::Select(Side::Right)),
            (Pad(B::DPadRight), RewardKey::Select(Side::Right)),
            (Key(KeyCode::Backspace), RewardKey::Skip),
            (Pad(B::East), RewardKey::Skip),
        ] {
            assert_eq!(reward_key(press), Some(key), "{press:?}");
        }
        assert_eq!(reward_key(Key(KeyCode::Digit4)), None);
        for (button, key) in [
            (B::DPadLeft, ComposeKey::Cursor(Side::Left)),
            (B::DPadRight, ComposeKey::Cursor(Side::Right)),
            (B::DPadUp, ComposeKey::Target(Side::Left)),
            (B::DPadDown, ComposeKey::Target(Side::Right)),
            (B::LeftTrigger, ComposeKey::Select(Side::Left)),
            (B::RightTrigger, ComposeKey::Select(Side::Right)),
            (B::South, ComposeKey::PlaceSelected),
            (B::East, ComposeKey::Remove),
            (B::West, ComposeKey::Audition),
            (B::North, ComposeKey::Perform),
        ] {
            assert_eq!(compose_key(Pad(button)), Some(key), "{button:?}");
        }
        assert_eq!(compose_key(Pad(B::Start)), None);
        for (press, key) in [
            (Key(KeyCode::KeyJ), NoteKey::Hit(CardColor::Red)),
            (Key(KeyCode::KeyF), NoteKey::Hit(CardColor::Blue)),
            (Key(KeyCode::KeyK), NoteKey::Hit(CardColor::Yellow)),
            (Key(KeyCode::KeyD), NoteKey::Hit(CardColor::Green)),
            (Pad(B::East), NoteKey::Hit(CardColor::Red)),
            (Pad(B::West), NoteKey::Hit(CardColor::Blue)),
            (Pad(B::North), NoteKey::Hit(CardColor::Yellow)),
            (Pad(B::South), NoteKey::Hit(CardColor::Green)),
            (Key(KeyCode::Space), NoteKey::Parry),
            (Pad(B::LeftTrigger), NoteKey::Parry),
            (Pad(B::RightTrigger2), NoteKey::Parry),
        ] {
            assert_eq!(perform_key(press), Some(key), "{press:?}");
        }
        assert_eq!(
            perform_key(Pad(B::DPadUp)),
            None,
            "not every button parries"
        );
        assert_eq!(perform_key(Key(KeyCode::KeyL)), None);
    }

    /// Wrong-answer: selection that skips cards, stops at the ends, or
    /// moves the wrong way. Ruled-out-by: empty places skipped both ways,
    /// wrapping round, and a hand of one staying put.
    #[test]
    fn the_hand_selection_skips_empty_places_and_wraps() {
        use crypt_core::card::Card::*;
        let hand = [
            Some(StickStrike),
            None,
            Some(GuardRoll),
            None,
            Some(KickDrum),
        ];
        assert_eq!(next_card(&hand, 0, Side::Right), 2);
        assert_eq!(next_card(&hand, 2, Side::Right), 4);
        assert_eq!(next_card(&hand, 4, Side::Right), 0);
        assert_eq!(next_card(&hand, 0, Side::Left), 4);
        assert_eq!(next_card(&hand, 4, Side::Left), 2);
        assert_eq!(next_card(&hand, 2, Side::Left), 0);
        let one = [None, None, Some(StickStrike), None, None];
        assert_eq!(next_card(&one, 2, Side::Right), 2);
        assert_eq!(next_card(&one, 2, Side::Left), 2);
    }

    #[test]
    fn skipping_keeps_the_deck() {
        let mut app = app();
        clear_room(&mut app);
        press(&mut app, KeyCode::Backspace);
        let r = run(&app);
        assert_eq!((r.reward, r.room, r.deck.len()), (None, 1, 10));
        assert_eq!(r.deck, starter_deck());
    }

    #[test]
    fn a_refusal_names_the_card() {
        use crypt_core::card::Card::*;
        assert_eq!(
            refusal(PlaceError::NotOnABeat, Some(Upstroke)),
            "Upstroke must start on an odd beat"
        );
        assert_eq!(
            refusal(PlaceError::NotOffBeat, Some(Push)),
            "Push goes on an even beat"
        );
        assert_eq!(
            refusal(PlaceError::NotOnTheBackbeat, Some(Backbeat)),
            "Backbeat goes on beat 3 or 7"
        );
    }

    #[test]
    fn clearing_room_3_offers_a_reward_and_only_the_boss_wins_the_run() {
        let mut app = app();
        app.world_mut().resource_mut::<RunState>().room = 2;
        clear_room(&mut app);
        assert!(run(&app).reward.is_some());
        press(&mut app, KeyCode::Backspace);
        assert_eq!(
            run(&app).current_room().name,
            "The Basement - The Bone Drummer"
        );
        clear_room(&mut app);
        assert_eq!(run(&app).reward, None, "no reward after the boss");
        app.update();
        assert_eq!(run(&app).result, Some(RunResult::Victory));
    }

    #[test]
    fn a_room_ended_by_a_drum_solo_shows_its_banner_one_more_measure() {
        let mut app = app();
        let beat = run(&app).beat_seconds;
        let room = crypt_core::content::boss_room();
        app.world_mut().resource_mut::<RunState>().encounter =
            Encounter::start(Combat::with_draw_order(&room, vec![], 6), beat);
        press(&mut app, KeyCode::Enter);
        let end = run(&app).encounter.measure_end();
        at(&mut app, end);
        app.update();
        let ending = run(&app).ending.expect("the solo defeated the player");
        assert_eq!(ending.outcome, Outcome::Defeated);
        assert!((ending.at - (end + 4.0 * beat)).abs() < 1e-9);
    }
}
