//! Which sound each note on the staff makes (staff-sounds). Pure mappings
//! from the fight's state to cues, so the rules of what is heard are tested
//! without audio.

use bevy::prelude::*;
use crypt_core::card::Card;
use crypt_core::combat::{Combat, CombatEvent, Grade, Judgement, NoteState, Owner};
use crypt_core::encounter::Step;
use crypt_core::enemy::Move;

/// Every one-shot sound of the staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Rim,
    HiHat,
    Kick,
    Snare,
    TomHigh,
    TomLow,
    /// A missed note (staff-sounds FR-003).
    Thud,
    /// A finisher (staff-sounds FR-004).
    Crash,
    /// A parried enemy note (staff-sounds FR-005).
    Clang,
    Screech,
    Crack,
    Squelch,
    Rimshot,
    /// Ghost Note's quiet snare.
    GhostSnare,
    OpenHat,
    /// Cymbal Choke's cymbal cut short.
    Choke,
    /// The Echo Wisp's Echo.
    Whoosh,
    /// A wooden click: Clave and Cross Stick.
    Clave,
    Cowbell,
}

impl Sfx {
    pub const ALL: [Sfx; 19] = [
        Sfx::Rim,
        Sfx::HiHat,
        Sfx::Kick,
        Sfx::Snare,
        Sfx::TomHigh,
        Sfx::TomLow,
        Sfx::Thud,
        Sfx::Crash,
        Sfx::Clang,
        Sfx::Screech,
        Sfx::Crack,
        Sfx::Squelch,
        Sfx::Rimshot,
        Sfx::GhostSnare,
        Sfx::OpenHat,
        Sfx::Choke,
        Sfx::Whoosh,
        Sfx::Clave,
        Sfx::Cowbell,
    ];
}

/// Volume of a Good note's voice, and of a Good parry's clang
/// (staff-sounds FR-002, FR-005).
pub const SOFT: f32 = 0.6;

/// A sound to play now, at a volume from 0 to 1.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct PlaySfx {
    pub sfx: Sfx,
    pub volume: f32,
}

impl PlaySfx {
    fn full(sfx: Sfx) -> Self {
        PlaySfx { sfx, volume: 1.0 }
    }
}

/// The voice of the `note`-th note of `card`, from 0 (staff-sounds FR-001).
pub fn voice(card: Card, note: usize) -> Sfx {
    match card {
        Card::StickStrike => Sfx::Rim,
        Card::GuardRoll => Sfx::HiHat,
        Card::KickDrum => Sfx::Kick,
        Card::SnareRoll => Sfx::Snare,
        Card::DrumFill if note == 0 => Sfx::TomHigh,
        Card::DrumFill => Sfx::TomLow,
        Card::Rimshot => Sfx::Rimshot,
        Card::GhostNote => Sfx::GhostSnare,
        Card::Breath => Sfx::OpenHat,
        Card::CymbalChoke => Sfx::Choke,
        Card::Backbeat => Sfx::Snare,
        Card::SteadyHands => Sfx::HiHat,
        Card::Crescendo => [Sfx::TomLow, Sfx::TomHigh, Sfx::Snare][note.min(2)],
        Card::LockIn => Sfx::Kick,
        Card::Upstroke => Sfx::OpenHat,
        Card::Push => Sfx::Rimshot,
        Card::Clave | Card::CrossStick => Sfx::Clave,
        Card::Sidestick => Sfx::Rim,
        Card::Cowbell => Sfx::Cowbell,
    }
}

/// The sound of an enemy move that gets through (staff-sounds FR-005).
pub fn hit_sound(by: Move) -> Sfx {
    match by {
        Move::Swoop => Sfx::Screech,
        Move::Strike => Sfx::Crack,
        Move::Splat => Sfx::Squelch,
        Move::Echo => Sfx::Whoosh,
        Move::Call => Sfx::TomLow,
    }
}

/// The player's voice for the note on `slot`, if it is one of theirs.
fn player_voice(combat: &Combat, slot: u8) -> Option<Sfx> {
    combat.placements().iter().find_map(|p| {
        let note = p.note_slots().position(|s| s == slot)?;
        Some(voice(p.card, note))
    })
}

/// What a judged note sounds like (staff-sounds FR-002..FR-005). `combat`
/// is the fight after the step.
pub fn step_cues(combat: &Combat, step: &Step) -> Vec<PlaySfx> {
    let (slot, judgement, events) = match step {
        Step::Note {
            slot,
            judgement,
            events,
        } => (slot, judgement, events),
        Step::MeasureEnd { events } => return call_cues(events),
    };
    let Some(note) = combat
        .notes()
        .iter()
        .find(|n| n.slot == *slot && !matches!(n.state, NoteState::Removed | NoteState::Skipped))
    else {
        return Vec::new();
    };
    let mut cues = Vec::new();
    match (note.owner, judgement) {
        (Owner::Player(_), Some(Judgement::Hit(grade))) => {
            if let Some(sfx) = player_voice(combat, *slot) {
                cues.push(PlaySfx {
                    sfx,
                    volume: if *grade == Grade::Perfect { 1.0 } else { SOFT },
                });
            }
        }
        (Owner::Player(_), _) => cues.push(PlaySfx::full(Sfx::Thud)),
        (Owner::Enemy(..), Some(Judgement::Hit(grade))) => cues.push(PlaySfx {
            sfx: Sfx::Clang,
            volume: if *grade == Grade::Perfect { 1.0 } else { SOFT },
        }),
        (Owner::Enemy(_, by), _) => cues.push(PlaySfx::full(hit_sound(by))),
    }
    if events
        .iter()
        .any(|e| matches!(e, CombatEvent::Finisher { .. }))
    {
        cues.push(PlaySfx::full(Sfx::Crash));
    }
    cues
}

/// staff-sounds FR-010: an answered call crashes; a drum solo rolls in.
fn call_cues(events: &[CombatEvent]) -> Vec<PlaySfx> {
    events
        .iter()
        .filter_map(|e| match e {
            CombatEvent::CallAnswered { .. } => Some(PlaySfx::full(Sfx::Crash)),
            CombatEvent::CallUnanswered { .. } => Some(PlaySfx::full(Sfx::Snare)),
            _ => None,
        })
        .collect()
}

/// What `slot` sounds like in an audition, as written (staff-sounds FR-008).
pub fn audition_cues(combat: &Combat, slot: u8) -> Vec<PlaySfx> {
    let mut cues: Vec<PlaySfx> = player_voice(combat, slot)
        .map(PlaySfx::full)
        .into_iter()
        .collect();
    for n in combat.notes() {
        if let Owner::Enemy(_, by) = n.owner
            && n.slot == slot
            && n.state != NoteState::Removed
        {
            cues.push(PlaySfx::full(hit_sound(by)));
        }
    }
    cues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crypt_core::card::Card::*;
    use crypt_core::content::room_1;

    const PERFECT: Judgement = Judgement::Hit(Grade::Perfect);
    const GOOD: Judgement = Judgement::Hit(Grade::Good);

    fn sounds(cues: &[PlaySfx]) -> Vec<(Sfx, f32)> {
        cues.iter().map(|c| (c.sfx, c.volume)).collect()
    }

    /// Room 1 with `order` in hand: the Swoop on 3, the Strike on 5.
    fn combat(order: &[Card]) -> Combat {
        Combat::with_draw_order(&room_1(), order.to_vec(), 30)
    }

    /// Judges the note on `slot` and returns its step.
    fn judge(c: &mut Combat, slot: u8, judgement: Judgement) -> Step {
        let i = c
            .notes()
            .iter()
            .position(|n| n.slot == slot && n.is_pending())
            .unwrap();
        let events = c.judge(i, judgement);
        Step::Note {
            slot,
            judgement: Some(judgement),
            events,
        }
    }

    #[test]
    fn each_card_has_its_voice_and_drum_fill_two() {
        let voices: Vec<_> = [StickStrike, GuardRoll, KickDrum, SnareRoll]
            .map(|c| voice(c, 0))
            .into();
        assert_eq!(voices, [Sfx::Rim, Sfx::HiHat, Sfx::Kick, Sfx::Snare]);
        assert_eq!(voice(SnareRoll, 3), Sfx::Snare);
        assert_eq!(
            (voice(DrumFill, 0), voice(DrumFill, 1)),
            (Sfx::TomHigh, Sfx::TomLow)
        );
        let positional: Vec<_> = [Rimshot, GhostNote, Breath, CymbalChoke]
            .map(|c| voice(c, 0))
            .into();
        assert_eq!(
            positional,
            [Sfx::Rimshot, Sfx::GhostSnare, Sfx::OpenHat, Sfx::Choke]
        );
        assert_eq!(hit_sound(Move::Echo), Sfx::Whoosh);
        let rewards: Vec<_> = [
            Backbeat,
            SteadyHands,
            LockIn,
            Upstroke,
            Push,
            Clave,
            Sidestick,
            Cowbell,
            CrossStick,
        ]
        .map(|c| voice(c, 0))
        .into();
        assert_eq!(
            rewards,
            [
                Sfx::Snare,
                Sfx::HiHat,
                Sfx::Kick,
                Sfx::OpenHat,
                Sfx::Rimshot,
                Sfx::Clave,
                Sfx::Rim,
                Sfx::Cowbell,
                Sfx::Clave
            ]
        );
        let crescendo: Vec<_> = (0..3).map(|n| voice(Crescendo, n)).collect();
        assert_eq!(crescendo, [Sfx::TomLow, Sfx::TomHigh, Sfx::Snare]);
    }

    #[test]
    fn a_played_note_sounds_its_voice_softer_when_good() {
        let mut c = combat(&[DrumFill, StickStrike]);
        c.place(0, 1).unwrap();
        c.place(1, 4).unwrap();
        c.perform();
        let step = judge(&mut c, 1, PERFECT);
        assert_eq!(sounds(&step_cues(&c, &step)), [(Sfx::TomHigh, 1.0)]);
        let step = judge(&mut c, 2, GOOD);
        assert_eq!(sounds(&step_cues(&c, &step)), [(Sfx::TomLow, SOFT)]);
    }

    #[test]
    fn a_miss_thuds_and_the_failed_card_falls_silent() {
        let mut c = combat(&[SnareRoll, StickStrike]);
        c.place(1, 1).unwrap();
        c.perform();
        let step = judge(&mut c, 1, Judgement::Miss);
        assert_eq!(sounds(&step_cues(&c, &step)), [(Sfx::Thud, 1.0)]);
        // A skipped note has no step, so it is never heard.
        assert!(step_cues(&c, &Step::MeasureEnd { events: vec![] }).is_empty());
    }

    #[test]
    fn the_last_card_of_a_clean_measure_adds_a_crash() {
        let mut c = combat(&[StickStrike]);
        c.place(0, 1).unwrap();
        c.perform();
        let step = judge(&mut c, 1, GOOD);
        assert_eq!(
            sounds(&step_cues(&c, &step)),
            [(Sfx::Rim, SOFT), (Sfx::Crash, 1.0)]
        );
    }

    #[test]
    fn enemy_notes_clang_when_parried_and_hit_when_not() {
        let mut c = combat(&[]);
        c.perform();
        let step = judge(&mut c, 3, PERFECT);
        assert_eq!(sounds(&step_cues(&c, &step)), [(Sfx::Clang, 1.0)]);
        let step = judge(&mut c, 5, Judgement::Miss);
        assert_eq!(sounds(&step_cues(&c, &step)), [(Sfx::Crack, 1.0)]);
        let mut c = combat(&[]);
        c.perform();
        let step = judge(&mut c, 3, GOOD);
        assert_eq!(sounds(&step_cues(&c, &step)), [(Sfx::Clang, SOFT)]);
        // An unparryable note landing has no judgement: its own sound.
        assert_eq!(hit_sound(Move::Splat), Sfx::Squelch);
        assert_eq!(hit_sound(Move::Swoop), Sfx::Screech);
    }

    #[test]
    fn an_audition_plays_every_note_as_written() {
        let mut c = combat(&[KickDrum, DrumFill]);
        c.place(0, 1).unwrap();
        c.place(1, 6).unwrap();
        let at = |slot| sounds(&audition_cues(&c, slot));
        assert_eq!(at(1), [(Sfx::Kick, 1.0)]);
        assert!(at(2).is_empty(), "Kick Drum's rest");
        assert_eq!(at(3), [(Sfx::Screech, 1.0)], "the Bat's Swoop");
        assert_eq!(at(5), [(Sfx::Crack, 1.0)], "the Skeleton's Strike");
        assert_eq!(at(6), [(Sfx::TomHigh, 1.0)]);
        assert_eq!(at(7), [(Sfx::TomLow, 1.0)]);
        assert!(at(8).is_empty());
    }
}
