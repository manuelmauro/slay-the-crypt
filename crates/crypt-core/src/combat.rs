//! Real-time combat in rounds: the enemies write their notes on an
//! eight-slot timeline, and the player fires the cards in hand on the open
//! slots and parries the enemy notes, slot by slot (combat,
//! pure-beat-stepped-combat-core).

use std::collections::VecDeque;

use crate::card::{self, Card};
use crate::content::Room;
use crate::enemy::{Enemy, EnemyId, EnemyKind, Move};
use crate::groove::Groove;
use crate::rng::SplitMix64;

/// Slots on the timeline: the two execution bars, one beat each (combat FR-004).
pub const SLOTS: u8 = 8;
/// The downbeats: the first beat of each execution bar (combat FR-004).
pub const DOWNBEATS: [u8; 2] = [1, 5];
/// Cards in a full hand, one per card key (combat FR-005).
pub const HAND_SIZE: usize = 4;
/// Damage a Perfect parry deals back (combat FR-011).
pub const COUNTER_DAMAGE: u32 = 2;
/// The slot a finisher fires on (combat FR-017).
pub const FINISHER_SLOT: u8 = 8;
/// What a finisher adds to its card's damage or block (combat FR-017).
pub const FINISHER_BONUS: u32 = 3;

/// A graded press (beat-and-timing FR-006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Perfect,
    Good,
}

/// How a slot was played (beat-and-timing FR-006, FR-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judgement {
    Hit(Grade),
    Miss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Cleared { gold: u32 },
    Defeated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player {
    pub hp: u32,
    pub block: u32,
    pub evade: bool,
}

/// What the player did on an open slot (combat FR-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    /// A card fired from hand place `place`.
    Fired {
        place: usize,
        card: Card,
        grade: Grade,
    },
    /// The slot was spent by a press off the beat; no card fired.
    Missed,
}

/// Who Attacks hit (combat FR-010).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Targeting {
    /// The leftmost enemy that is not airborne.
    Auto,
    Focus(EnemyId),
}

/// Why a card could not fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireError {
    /// The fight is over.
    Over,
    NoSuchCard,
    /// The slot holds an enemy note, or is off the timeline.
    NotOpen,
    /// A card already fired there, or the slot was spent.
    AlreadyPlayed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteState {
    Pending,
    /// Parried.
    Played(Grade),
    Missed,
    /// An unparryable note that has happened (basement-enemies FR-003).
    Landed,
    /// Taken off the timeline by a stagger or a death.
    Removed,
}

/// An enemy's note on the timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub slot: u8,
    pub enemy: EnemyId,
    pub by: Move,
    pub state: NoteState,
}

impl Note {
    /// Whether Space answers it (basement-enemies FR-003).
    pub fn parryable(&self) -> bool {
        self.by.parryable()
    }

    pub fn is_pending(&self) -> bool {
        self.state == NoteState::Pending
    }

    /// Whether it still holds its slot.
    pub fn is_on_timeline(&self) -> bool {
        self.state != NoteState::Removed
    }
}

/// Everything that happened, in order, for presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CombatEvent {
    RoundBegan {
        round: u32,
    },
    Reshuffled,
    CardFired {
        card: Card,
        grade: Grade,
        slot: u8,
    },
    /// A card fired on slot 8 of a clean round (combat FR-017).
    Finisher {
        card: Card,
    },
    /// An open slot spent by a press off the beat (beat-and-timing FR-008).
    SlotMissed {
        slot: u8,
    },
    /// An Attack at an airborne enemy (basement-enemies FR-001).
    AttackMissed {
        enemy: EnemyId,
    },
    EnemyDamaged {
        enemy: EnemyId,
        amount: u32,
    },
    EnemyStaggered {
        enemy: EnemyId,
    },
    /// An enemy note taken off the timeline by a stagger.
    NoteRemoved {
        enemy: EnemyId,
    },
    EnemyDied {
        enemy: EnemyId,
    },
    /// An enemy note happened.
    EnemyStruck {
        enemy: EnemyId,
        by: Move,
    },
    Parried {
        enemy: EnemyId,
        grade: Grade,
    },
    PlayerHit {
        by: EnemyId,
        amount: u32,
        absorbed: u32,
        evaded: bool,
    },
    BlockGained {
        amount: u32,
    },
    EvadeGained,
    DefenceExpired,
    GrooveSettled {
        tier: u8,
    },
    RoomCleared {
        gold: u32,
    },
    PlayerDefeated,
}

/// One room's fight.
#[derive(Clone, Debug)]
pub struct Combat {
    player: Player,
    /// Living enemies, left to right (combat FR-001).
    enemies: Vec<Enemy>,
    /// The four hand places, on D, F, J and K (combat FR-005).
    hand: [Option<Card>; HAND_SIZE],
    notes: Vec<Note>,
    /// What the player did on each open slot, slot 1 first.
    plays: [Option<Play>; SLOTS as usize],
    /// Top of the pile first.
    draw: VecDeque<Card>,
    discard: Vec<Card>,
    rng: SplitMix64,
    groove: Groove,
    round: u32,
    targeting: Targeting,
    /// Drum Fill's bonus (drummer-starter-deck FR-004).
    fill: Option<u32>,
    /// Whether a judged slot was a Miss this round (combat FR-017, FR-018).
    missed: bool,
    /// Whether a card fired this round (combat FR-018).
    fired: bool,
    lost_hp: bool,
    base_gold: u32,
    outcome: Option<Outcome>,
}

impl Combat {
    /// A fight with the deck shuffled from `seed` (combat FR-005).
    pub fn new(room: &Room, mut deck: Vec<Card>, hp: u32, seed: u64) -> Self {
        let mut rng = SplitMix64::new(seed);
        rng.shuffle(&mut deck);
        Self::build(room, deck, hp, rng)
    }

    /// A fight whose draw pile is `order`, top first (basement-encounters FR-003).
    pub fn with_draw_order(room: &Room, order: Vec<Card>, hp: u32) -> Self {
        Self::build(room, order, hp, SplitMix64::new(0))
    }

    fn build(room: &Room, draw: Vec<Card>, hp: u32, rng: SplitMix64) -> Self {
        let mut combat = Combat {
            player: Player {
                hp,
                block: 0,
                evade: false,
            },
            enemies: room
                .enemies
                .iter()
                .enumerate()
                .map(|(i, &spec)| Enemy::new(EnemyId(i), spec))
                .collect(),
            hand: [None; HAND_SIZE],
            notes: Vec::new(),
            plays: [None; SLOTS as usize],
            draw: draw.into(),
            discard: Vec::new(),
            rng,
            groove: Groove::default(),
            round: 0,
            targeting: Targeting::Auto,
            fill: None,
            missed: false,
            fired: false,
            lost_hp: false,
            base_gold: room.base_gold,
            outcome: None,
        };
        combat.begin_round(&mut Vec::new());
        combat
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    /// Living enemies, left to right.
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    pub fn enemy(&self, id: EnemyId) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.id == id)
    }

    /// The hand's four places, on D, F, J and K (combat FR-005).
    pub fn hand(&self) -> &[Option<Card>; HAND_SIZE] {
        &self.hand
    }

    /// The enemy notes of this round, in no particular order; each knows its slot.
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    pub fn draw_pile(&self) -> usize {
        self.draw.len()
    }

    pub fn discard_pile(&self) -> usize {
        self.discard.len()
    }

    pub fn groove(&self) -> Groove {
        self.groove
    }

    /// The current round, from 1.
    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn targeting(&self) -> Targeting {
        self.targeting
    }

    pub fn fill_bonus(&self) -> Option<u32> {
        self.fill
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// The index of the enemy note holding `slot`, if any.
    pub fn note_at(&self, slot: u8) -> Option<usize> {
        self.notes
            .iter()
            .position(|n| n.slot == slot && n.is_on_timeline())
    }

    /// Whether `slot` is open: on the timeline and holding no enemy note
    /// (combat FR-004).
    pub fn is_open(&self, slot: u8) -> bool {
        (1..=SLOTS).contains(&slot) && self.note_at(slot).is_none()
    }

    /// What the player did on `slot` this round.
    pub fn play_at(&self, slot: u8) -> Option<Play> {
        self.plays.get(usize::from(slot).wrapping_sub(1)).copied()?
    }

    /// Whether any enemy note still waits to be judged.
    pub fn has_pending_notes(&self) -> bool {
        self.notes.iter().any(Note::is_pending)
    }

    /// Whether a card fired on `slot` now would be a finisher (combat FR-017).
    pub fn finisher_ready(&self, slot: u8) -> bool {
        slot == FINISHER_SLOT && !self.missed
    }

    /// The slots right after a Bat's Swoops, when it is on the ground
    /// (basement-enemies FR-001). Empty for any other enemy.
    pub fn bat_opening(&self, id: EnemyId) -> Vec<u8> {
        if self.enemy(id).is_none_or(|e| e.kind != EnemyKind::Bat) {
            return Vec::new();
        }
        let mut slots: Vec<u8> = self
            .notes
            .iter()
            .filter(|n| n.enemy == id && n.by == Move::Swoop && n.is_on_timeline())
            .map(|n| n.slot + 1)
            .collect();
        slots.sort_unstable();
        slots
    }

    /// basement-enemies FR-001: a Bat is airborne except on its opening.
    pub fn airborne(&self, id: EnemyId, slot: u8) -> bool {
        self.enemy(id).is_some_and(|e| e.kind == EnemyKind::Bat)
            && !self.bat_opening(id).contains(&slot)
    }

    /// The enemy an Attack fired on `slot` would hit (combat FR-010).
    pub fn target_at(&self, slot: u8) -> Option<EnemyId> {
        if let Targeting::Focus(id) = self.targeting
            && self.enemy(id).is_some()
        {
            return Some(id);
        }
        self.enemies
            .iter()
            .find(|e| !self.airborne(e.id, slot))
            .or(self.enemies.first())
            .map(|e| e.id)
    }

    /// Tab: automatic targeting, then each living enemy from left to right,
    /// then automatic again (combat FR-010).
    pub fn cycle_focus(&mut self) {
        let next = match self.targeting {
            Targeting::Auto => 0,
            Targeting::Focus(id) => match self.enemies.iter().position(|e| e.id == id) {
                Some(i) => i + 1,
                None => 0,
            },
        };
        self.targeting = match self.enemies.get(next) {
            Some(e) => Targeting::Focus(e.id),
            None => Targeting::Auto,
        };
    }

    // Rounds (combat FR-003..FR-008, FR-013).

    fn begin_round(&mut self, events: &mut Vec<CombatEvent>) {
        self.round += 1;
        self.plays = [None; SLOTS as usize];
        self.missed = false;
        self.fired = false;
        self.lost_hp = false;
        events.push(CombatEvent::RoundBegan { round: self.round });
        for place in 0..HAND_SIZE {
            if self.hand[place].is_some() {
                continue;
            }
            if self.draw.is_empty() {
                if self.discard.is_empty() {
                    break;
                }
                let mut cards = std::mem::take(&mut self.discard);
                self.rng.shuffle(&mut cards);
                self.draw.extend(cards);
                events.push(CombatEvent::Reshuffled);
            }
            self.hand[place] = self.draw.pop_front();
        }
        self.notes = self
            .enemies
            .iter()
            .flat_map(|e| {
                e.notes().into_iter().map(|(slot, by)| Note {
                    slot,
                    enemy: e.id,
                    by,
                    state: NoteState::Pending,
                })
            })
            .collect();
        self.notes.sort_by_key(|n| n.slot);
    }

    /// Ends the execution and begins the next round (combat FR-006, FR-013).
    pub fn finish_round(&mut self) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        if self.outcome.is_some() {
            return events;
        }
        if self.player.block > 0 || self.player.evade {
            self.player.block = 0;
            self.player.evade = false;
            events.push(CombatEvent::DefenceExpired);
        }
        self.fill = None;
        self.groove.settle(self.fired && !self.missed, self.lost_hp);
        events.push(CombatEvent::GrooveSettled {
            tier: self.groove.tier(),
        });
        self.discard
            .extend(self.hand.iter_mut().filter_map(Option::take));
        for e in &mut self.enemies {
            e.next_round();
        }
        if let Targeting::Focus(id) = self.targeting
            && self.enemy(id).is_none()
        {
            self.targeting = Targeting::Auto;
        }
        self.begin_round(&mut events);
        events
    }

    // The execution (combat FR-009..FR-012).

    fn check_open(&self, slot: u8) -> Result<(), FireError> {
        if self.outcome.is_some() {
            return Err(FireError::Over);
        }
        if !self.is_open(slot) {
            return Err(FireError::NotOpen);
        }
        if self.play_at(slot).is_some() {
            return Err(FireError::AlreadyPlayed);
        }
        Ok(())
    }

    /// Fires the card in hand place `place` on open `slot` with `grade`
    /// (combat FR-007, FR-009). The card stays in hand.
    pub fn fire(
        &mut self,
        place: usize,
        slot: u8,
        grade: Grade,
    ) -> Result<Vec<CombatEvent>, FireError> {
        self.check_open(slot)?;
        let card = self
            .hand
            .get(place)
            .copied()
            .flatten()
            .ok_or(FireError::NoSuchCard)?;
        let mut events = Vec::new();
        self.plays[usize::from(slot - 1)] = Some(Play::Fired { place, card, grade });
        self.fired = true;
        events.push(CombatEvent::CardFired { card, grade, slot });
        let finisher = self.finisher_ready(slot);
        if finisher {
            events.push(CombatEvent::Finisher { card });
        }
        let extra = if finisher { FINISHER_BONUS } else { 0 };
        let perfect = grade == Grade::Perfect;
        match card {
            Card::StickStrike | Card::KickDrum => {
                self.attack(card, slot, perfect, extra, &mut events)
            }
            Card::GuardRoll => {
                let amount =
                    card::GUARD_BLOCK + if perfect { card::GUARD_PERFECT } else { 0 } + extra;
                self.player.block += amount;
                events.push(CombatEvent::BlockGained { amount });
            }
            Card::DrumFill => {
                self.player.evade = true;
                events.push(CombatEvent::EvadeGained);
                self.fill = Some(if perfect {
                    card::FILL_BONUS_PERFECT
                } else {
                    card::FILL_BONUS
                });
            }
            Card::SnareRoll => {
                let amount = card::SNARE_DAMAGE
                    + if perfect { card::SNARE_PERFECT } else { 0 }
                    + self.fill.take().unwrap_or(0)
                    + self.groove.damage_bonus()
                    + extra;
                let ids: Vec<EnemyId> = self.enemies.iter().map(|e| e.id).collect();
                for id in ids {
                    self.damage_enemy(id, amount, &mut events);
                    if self.outcome.is_some() {
                        break;
                    }
                }
            }
        }
        Ok(events)
    }

    /// Spends open `slot` as a Miss: no card fires there
    /// (beat-and-timing FR-008).
    pub fn miss_slot(&mut self, slot: u8) -> Vec<CombatEvent> {
        if self.check_open(slot).is_err() {
            return Vec::new();
        }
        self.plays[usize::from(slot - 1)] = Some(Play::Missed);
        self.missed = true;
        vec![CombatEvent::SlotMissed { slot }]
    }

    /// Judges the enemy note at `index` (combat FR-011). An unparryable note
    /// lands whatever the judgement.
    pub fn judge(&mut self, index: usize, judgement: Judgement) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        if self.outcome.is_some() || !self.notes.get(index).is_some_and(Note::is_pending) {
            return events;
        }
        let Note { enemy: id, by, .. } = self.notes[index];
        events.push(CombatEvent::EnemyStruck { enemy: id, by });
        let damage = by.damage();
        if !by.parryable() {
            self.notes[index].state = NoteState::Landed;
            self.damage_player(id, damage, &mut events);
            return events;
        }
        match judgement {
            Judgement::Hit(grade) => {
                self.notes[index].state = NoteState::Played(grade);
                events.push(CombatEvent::Parried { enemy: id, grade });
                if grade == Grade::Perfect {
                    self.damage_enemy(id, COUNTER_DAMAGE, &mut events);
                } else {
                    self.damage_player(id, damage / 2, &mut events);
                }
            }
            Judgement::Miss => {
                self.notes[index].state = NoteState::Missed;
                self.missed = true;
                self.damage_player(id, damage, &mut events);
            }
        }
        events
    }

    /// Stick Strike and Kick Drum (drummer-starter-deck FR-001, FR-002).
    fn attack(
        &mut self,
        card: Card,
        slot: u8,
        perfect: bool,
        extra: u32,
        events: &mut Vec<CombatEvent>,
    ) {
        let fill = self.fill.take().unwrap_or(0);
        let Some(target) = self.target_at(slot) else {
            return;
        };
        if self.airborne(target, slot) {
            events.push(CombatEvent::AttackMissed { enemy: target });
            return;
        }
        let downbeat = DOWNBEATS.contains(&slot);
        let (base, bonus) = if card == Card::KickDrum {
            let base = if downbeat {
                card::KICK_DOWNBEAT_DAMAGE
            } else {
                card::KICK_OFFBEAT_DAMAGE
            };
            (base, card::KICK_PERFECT)
        } else {
            (card::STRIKE_DAMAGE, card::STRIKE_PERFECT)
        };
        let amount =
            base + if perfect { bonus } else { 0 } + fill + self.groove.damage_bonus() + extra;
        let survived = self.damage_enemy(target, amount, events);
        if card.wants_a_downbeat() && downbeat && survived {
            self.stagger(target, slot, events);
        }
    }

    /// drummer-starter-deck FR-002: the enemy's later notes move one slot
    /// later, the latest first, or come off the timeline.
    fn stagger(&mut self, id: EnemyId, after: u8, events: &mut Vec<CombatEvent>) {
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
            e.staggered = true;
        }
        events.push(CombatEvent::EnemyStaggered { enemy: id });
        let mut later: Vec<usize> = (0..self.notes.len())
            .filter(|&i| {
                let n = self.notes[i];
                n.enemy == id && n.is_pending() && n.slot > after
            })
            .collect();
        later.sort_by_key(|&i| std::cmp::Reverse(self.notes[i].slot));
        for i in later {
            let to = self.notes[i].slot + 1;
            let occupied = self
                .notes
                .iter()
                .enumerate()
                .any(|(j, n)| j != i && n.slot == to && n.is_on_timeline());
            if to > SLOTS || occupied {
                self.notes[i].state = NoteState::Removed;
                events.push(CombatEvent::NoteRemoved { enemy: id });
            } else {
                self.notes[i].slot = to;
            }
        }
    }

    // Damage (combat FR-012, FR-015).

    fn damage_player(&mut self, by: EnemyId, amount: u32, events: &mut Vec<CombatEvent>) {
        if amount == 0 {
            return;
        }
        if std::mem::take(&mut self.player.evade) {
            events.push(CombatEvent::PlayerHit {
                by,
                amount,
                absorbed: amount,
                evaded: true,
            });
            return;
        }
        let absorbed = amount.min(self.player.block);
        self.player.block -= absorbed;
        let rest = amount - absorbed;
        if rest > 0 {
            self.lost_hp = true;
        }
        self.player.hp = self.player.hp.saturating_sub(rest);
        events.push(CombatEvent::PlayerHit {
            by,
            amount,
            absorbed,
            evaded: false,
        });
        if self.player.hp == 0 {
            self.outcome = Some(Outcome::Defeated);
            events.push(CombatEvent::PlayerDefeated);
        }
    }

    /// Returns whether the enemy survived.
    fn damage_enemy(&mut self, id: EnemyId, amount: u32, events: &mut Vec<CombatEvent>) -> bool {
        let Some(enemy) = self.enemies.iter_mut().find(|e| e.id == id) else {
            return false;
        };
        enemy.hp = enemy.hp.saturating_sub(amount);
        events.push(CombatEvent::EnemyDamaged { enemy: id, amount });
        if enemy.hp > 0 {
            return true;
        }
        self.enemies.retain(|e| e.id != id);
        for n in &mut self.notes {
            if n.enemy == id && n.is_pending() {
                n.state = NoteState::Removed;
            }
        }
        events.push(CombatEvent::EnemyDied { enemy: id });
        if self.enemies.is_empty() {
            let gold = self.base_gold * u32::from(self.groove.tier());
            self.outcome = Some(Outcome::Cleared { gold });
            events.push(CombatEvent::RoomCleared { gold });
        }
        false
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::card::Card::*;
    use crate::enemy::EnemySpec;

    pub const DUMMY: EnemySpec = EnemySpec {
        kind: EnemyKind::Dummy,
        phase: 0,
        slots: [0, 0],
    };

    fn room(enemies: Vec<EnemySpec>) -> Room {
        Room {
            name: "test",
            base_gold: 10,
            enemies,
        }
    }

    pub fn fight(enemies: Vec<EnemySpec>, order: &[Card]) -> Combat {
        Combat::with_draw_order(&room(enemies), order.to_vec(), 30)
    }

    const PERFECT: Judgement = Judgement::Hit(Grade::Perfect);
    const GOOD: Judgement = Judgement::Hit(Grade::Good);
    const MISS: Judgement = Judgement::Miss;
    const P: Grade = Grade::Perfect;
    const G: Grade = Grade::Good;

    /// Fires the first copy of `card` in hand on `slot`.
    fn fire(c: &mut Combat, card: Card, slot: u8, grade: Grade) -> Vec<CombatEvent> {
        let place = c
            .hand()
            .iter()
            .position(|&h| h == Some(card))
            .expect("in hand");
        c.fire(place, slot, grade).expect("an open slot")
    }

    /// Judges the enemy note on `slot`.
    fn answer(c: &mut Combat, slot: u8, judgement: Judgement) -> Vec<CombatEvent> {
        let i = c.note_at(slot).expect("an enemy note");
        c.judge(i, judgement)
    }

    fn damage_dealt(events: &[CombatEvent]) -> Vec<u32> {
        events
            .iter()
            .filter_map(|e| match e {
                CombatEvent::EnemyDamaged { amount, .. } => Some(*amount),
                _ => None,
            })
            .collect()
    }

    fn hp_of(c: &Combat, id: usize) -> Option<u32> {
        c.enemy(EnemyId(id)).map(|e| e.hp)
    }

    fn slots_of(c: &Combat) -> Vec<(u8, NoteState)> {
        let mut v: Vec<_> = c.notes().iter().map(|n| (n.slot, n.state)).collect();
        v.sort_by_key(|n| n.0);
        v
    }

    const PENDING: NoteState = NoteState::Pending;
    const REMOVED: NoteState = NoteState::Removed;

    // combat FR-003..FR-008

    #[test]
    fn a_round_deals_four_cards_and_writes_the_enemy_notes() {
        let c = fight(
            vec![EnemySpec::skeleton([4, 8]), DUMMY],
            &[StickStrike, GuardRoll, KickDrum, DrumFill, SnareRoll],
        );
        assert_eq!(c.round(), 1);
        assert_eq!(
            c.hand(),
            &[
                Some(StickStrike),
                Some(GuardRoll),
                Some(KickDrum),
                Some(DrumFill)
            ]
        );
        assert_eq!((c.draw_pile(), c.discard_pile()), (1, 0));
        assert_eq!(slots_of(&c), [(4, PENDING), (8, PENDING)]);
        assert!(c.is_open(1) && !c.is_open(4) && !c.is_open(0) && !c.is_open(9));
    }

    #[test]
    fn a_shuffled_deck_depends_on_the_seed() {
        let deck = card::starter_deck();
        let a = Combat::new(&room(vec![DUMMY]), deck.clone(), 30, 1);
        let b = Combat::new(&room(vec![DUMMY]), deck.clone(), 30, 1);
        let c = Combat::new(&room(vec![DUMMY]), deck, 30, 2);
        assert_eq!(a.hand(), b.hand());
        let draws = |c: &Combat| {
            let mut c = c.clone();
            (0..5)
                .flat_map(|_| {
                    let h = *c.hand();
                    c.finish_round();
                    h
                })
                .collect::<Vec<_>>()
        };
        assert_ne!(draws(&a), draws(&c));
    }

    #[test]
    fn every_card_goes_to_the_discard_and_four_new_ones_are_drawn() {
        let order = [
            StickStrike,
            StickStrike,
            GuardRoll,
            KickDrum,
            SnareRoll,
            DrumFill,
            GuardRoll,
            GuardRoll,
        ];
        let mut c = fight(vec![DUMMY], &order);
        fire(&mut c, StickStrike, 1, G);
        c.finish_round();
        assert_eq!(c.round(), 2);
        assert_eq!(
            c.hand(),
            &[
                Some(SnareRoll),
                Some(DrumFill),
                Some(GuardRoll),
                Some(GuardRoll)
            ]
        );
        assert_eq!((c.draw_pile(), c.discard_pile()), (0, 4));
        // The next draw reshuffles the discard pile.
        let events = c.finish_round();
        assert!(events.contains(&CombatEvent::Reshuffled));
        assert_eq!(c.hand().iter().flatten().count(), 4);
        assert_eq!((c.draw_pile(), c.discard_pile()), (4, 0));
    }

    #[test]
    fn a_small_deck_draws_what_it_has() {
        let c = fight(vec![DUMMY], &[StickStrike, GuardRoll]);
        assert_eq!(c.hand(), &[Some(StickStrike), Some(GuardRoll), None, None]);
    }

    #[test]
    fn a_card_fires_on_every_open_slot_and_stays_in_hand() {
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        for slot in 1..SLOTS {
            assert_eq!(c.fire(0, slot, G).map(|e| damage_dealt(&e)), Ok(vec![4]));
        }
        assert_eq!(c.fire(0, 8, G).map(|e| damage_dealt(&e)), Ok(vec![7]));
        assert_eq!(hp_of(&c, 0), Some(99 - 4 * 7 - 7), "slot 8 is a finisher");
        assert_eq!(c.hand()[0], Some(StickStrike));
    }

    // combat FR-009

    #[test]
    fn one_card_fires_per_open_slot_and_none_on_an_enemy_note() {
        let mut c = fight(
            vec![EnemySpec::skeleton([4, 8]), DUMMY],
            &[StickStrike, GuardRoll],
        );
        assert!(c.fire(0, 1, G).is_ok());
        assert_eq!(c.fire(1, 1, G), Err(FireError::AlreadyPlayed));
        assert_eq!(c.fire(0, 4, G), Err(FireError::NotOpen));
        assert_eq!(c.fire(2, 2, G), Err(FireError::NoSuchCard));
        assert_eq!(
            c.play_at(1),
            Some(Play::Fired {
                place: 0,
                card: StickStrike,
                grade: G
            })
        );
        assert_eq!(c.play_at(2), None);
    }

    #[test]
    fn a_spent_slot_fires_nothing_and_cannot_be_played_again() {
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        assert_eq!(c.miss_slot(2), [CombatEvent::SlotMissed { slot: 2 }]);
        assert_eq!(c.play_at(2), Some(Play::Missed));
        assert_eq!(c.fire(0, 2, P), Err(FireError::AlreadyPlayed));
        assert!(c.miss_slot(2).is_empty());
        assert_eq!(hp_of(&c, 0), Some(99));
    }

    #[test]
    fn nothing_fires_once_the_fight_is_over() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[SnareRoll]);
        for slot in [1, 3, 4] {
            fire(&mut c, SnareRoll, slot, G);
        }
        assert!(c.outcome().is_some());
        assert_eq!(c.fire(0, 7, G), Err(FireError::Over));
        assert!(c.miss_slot(7).is_empty());
        assert!(c.finish_round().is_empty());
    }

    // combat FR-010

    #[test]
    fn automatic_targeting_skips_an_airborne_bat() {
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY], &[StickStrike]);
        // Swoops on 2 and 6: the Bat is on the ground on 3 and 7.
        assert_eq!(c.target_at(1), Some(EnemyId(1)));
        assert_eq!(c.target_at(3), Some(EnemyId(0)));
        fire(&mut c, StickStrike, 1, G);
        fire(&mut c, StickStrike, 3, G);
        assert_eq!((hp_of(&c, 0), hp_of(&c, 1)), (Some(2), Some(95)));
    }

    #[test]
    fn an_airborne_bat_alone_is_still_targeted_and_missed() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[StickStrike]);
        assert_eq!(c.target_at(1), Some(EnemyId(0)));
        let events = fire(&mut c, StickStrike, 1, P);
        assert!(events.contains(&CombatEvent::AttackMissed { enemy: EnemyId(0) }));
        assert_eq!(hp_of(&c, 0), Some(6));
    }

    #[test]
    fn tab_cycles_the_focus_through_the_row_and_back_to_automatic() {
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY, DUMMY], &[StickStrike]);
        let mut seen = vec![c.targeting()];
        for _ in 0..4 {
            c.cycle_focus();
            seen.push(c.targeting());
        }
        use Targeting::*;
        assert_eq!(
            seen,
            [
                Auto,
                Focus(EnemyId(0)),
                Focus(EnemyId(1)),
                Focus(EnemyId(2)),
                Auto
            ]
        );
    }

    #[test]
    fn a_focused_enemy_takes_every_attack_even_airborne() {
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY, DUMMY], &[StickStrike]);
        c.cycle_focus();
        c.cycle_focus();
        c.cycle_focus(); // the second Dummy
        fire(&mut c, StickStrike, 1, G);
        assert_eq!((hp_of(&c, 1), hp_of(&c, 2)), (Some(99), Some(95)));
        // Focusing the Bat while it is airborne misses.
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY], &[StickStrike]);
        c.cycle_focus();
        let events = fire(&mut c, StickStrike, 1, G);
        assert!(events.contains(&CombatEvent::AttackMissed { enemy: EnemyId(0) }));
    }

    #[test]
    fn a_dead_focus_returns_targeting_to_automatic() {
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY], &[StickStrike, StickStrike]);
        c.cycle_focus(); // the Bat
        fire(&mut c, StickStrike, 3, P); // 6: it dies
        assert_eq!(hp_of(&c, 0), None);
        assert_eq!(c.target_at(4), Some(EnemyId(1)));
        c.finish_round();
        assert_eq!(c.targeting(), Targeting::Auto);
        // Tab after a dead focus starts again from the left of the row.
        let mut c = fight(vec![DUMMY, EnemySpec::bat(0), DUMMY], &[SnareRoll]);
        c.cycle_focus();
        c.cycle_focus(); // the Bat
        for slot in [1, 3, 4] {
            fire(&mut c, SnareRoll, slot, G);
        }
        assert_eq!(hp_of(&c, 1), None);
        c.cycle_focus();
        assert_eq!(c.targeting(), Targeting::Focus(EnemyId(0)));
    }

    // combat FR-011

    #[test]
    fn a_perfect_parry_prevents_the_hit_and_counters() {
        let mut c = fight(vec![EnemySpec::skeleton([2, 6])], &[]);
        let events = answer(&mut c, 2, PERFECT);
        assert!(events.contains(&CombatEvent::Parried {
            enemy: EnemyId(0),
            grade: P
        }));
        assert_eq!(c.player().hp, 30);
        assert_eq!(hp_of(&c, 0), Some(12));
    }

    #[test]
    fn a_good_parry_halves_and_a_miss_lets_it_all_through() {
        let mut c = fight(vec![EnemySpec::skeleton([2, 6])], &[]);
        answer(&mut c, 2, GOOD);
        assert_eq!(c.player().hp, 28);
        answer(&mut c, 6, MISS);
        assert_eq!(c.player().hp, 23);
        assert_eq!(
            slots_of(&c),
            [(2, NoteState::Played(G)), (6, NoteState::Missed)]
        );
        assert!(!c.has_pending_notes());
        assert!(c.judge(0, PERFECT).is_empty(), "judged once");
    }

    #[test]
    fn splat_cannot_be_parried_but_block_absorbs_it() {
        let mut c = fight(vec![EnemySpec::slime(1)], &[GuardRoll]);
        assert!(!c.notes()[0].parryable());
        answer(&mut c, 7, PERFECT);
        assert_eq!(c.player().hp, 26);
        assert_eq!(c.notes()[0].state, NoteState::Landed);
        assert_eq!(hp_of(&c, 0), Some(20), "no counter");
        let mut c = fight(vec![EnemySpec::slime(1)], &[GuardRoll]);
        fire(&mut c, GuardRoll, 1, G);
        answer(&mut c, 7, MISS);
        assert_eq!((c.player().hp, c.player().block), (30, 0));
    }

    // combat FR-012

    #[test]
    fn a_dead_enemy_takes_its_notes_off_and_opens_their_slots() {
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY], &[StickStrike]);
        c.cycle_focus();
        answer(&mut c, 2, PERFECT); // 4 left
        fire(&mut c, StickStrike, 3, G);
        assert_eq!(hp_of(&c, 0), None);
        assert_eq!(slots_of(&c), [(2, NoteState::Played(P)), (6, REMOVED)]);
        assert!(c.is_open(6));
    }

    #[test]
    fn clearing_the_room_ends_the_fight() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[StickStrike]);
        answer(&mut c, 2, PERFECT);
        let events = fire(&mut c, StickStrike, 3, G);
        assert_eq!(events.last(), Some(&CombatEvent::RoomCleared { gold: 10 }));
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 10 }));
        assert!(c.judge(0, PERFECT).is_empty());
    }

    #[test]
    fn defeat_ends_the_fight_at_once() {
        let mut c = Combat::with_draw_order(&room(vec![EnemySpec::skeleton([2, 6])]), vec![], 7);
        answer(&mut c, 2, MISS);
        let events = answer(&mut c, 6, MISS);
        assert_eq!(events.last(), Some(&CombatEvent::PlayerDefeated));
        assert_eq!(c.player().hp, 0);
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
    }

    // combat FR-013..FR-016

    #[test]
    fn block_evade_and_fill_expire_at_the_end_of_the_round() {
        let mut c = fight(vec![DUMMY], &[GuardRoll, DrumFill]);
        fire(&mut c, GuardRoll, 1, G);
        fire(&mut c, DrumFill, 2, G);
        assert_eq!(c.fill_bonus(), Some(3));
        let events = c.finish_round();
        assert!(events.contains(&CombatEvent::DefenceExpired));
        assert_eq!(
            *c.player(),
            Player {
                hp: 30,
                block: 0,
                evade: false
            }
        );
        assert_eq!(c.fill_bonus(), None);
        // Nothing to expire, nothing said.
        assert!(!c.finish_round().contains(&CombatEvent::DefenceExpired));
    }

    #[test]
    fn evade_or_block_alone_expires_too() {
        let mut c = fight(vec![DUMMY], &[GuardRoll]);
        fire(&mut c, GuardRoll, 1, G);
        assert!(c.finish_round().contains(&CombatEvent::DefenceExpired));
        let mut c = fight(vec![DUMMY], &[DrumFill]);
        fire(&mut c, DrumFill, 1, G);
        assert!(c.finish_round().contains(&CombatEvent::DefenceExpired));
        assert!(!c.player().evade);
    }

    #[test]
    fn evade_prevents_a_whole_hit_before_block() {
        let mut c = fight(vec![EnemySpec::skeleton([4, 8])], &[GuardRoll, DrumFill]);
        fire(&mut c, GuardRoll, 1, G);
        fire(&mut c, DrumFill, 2, G);
        answer(&mut c, 4, MISS);
        assert_eq!(
            (c.player().hp, c.player().block, c.player().evade),
            (30, 4, false)
        );
        answer(&mut c, 8, MISS);
        assert_eq!((c.player().hp, c.player().block), (29, 0));
    }

    #[test]
    fn a_good_parry_reduces_before_evade_and_a_perfect_one_saves_it() {
        let mut c = fight(vec![EnemySpec::skeleton([4, 8])], &[DrumFill]);
        fire(&mut c, DrumFill, 1, G);
        answer(&mut c, 4, PERFECT);
        assert!(c.player().evade, "nothing got through");
        answer(&mut c, 8, GOOD);
        assert!(!c.player().evade);
        assert_eq!(c.player().hp, 30);
    }

    #[test]
    fn evade_does_not_stack_and_block_adds_up() {
        let mut c = fight(vec![EnemySpec::skeleton([4, 8])], &[DrumFill, GuardRoll]);
        fire(&mut c, DrumFill, 1, G);
        fire(&mut c, DrumFill, 2, G);
        answer(&mut c, 4, MISS);
        answer(&mut c, 8, MISS);
        assert_eq!(c.player().hp, 25);
        let mut c = fight(vec![DUMMY], &[GuardRoll]);
        fire(&mut c, GuardRoll, 1, G);
        fire(&mut c, GuardRoll, 2, P);
        assert_eq!(c.player().block, 10);
    }

    // combat FR-017

    #[test]
    fn a_card_on_slot_8_of_a_clean_round_is_a_finisher() {
        let mut c = fight(vec![DUMMY], &[StickStrike, GuardRoll, DrumFill]);
        assert!(c.finisher_ready(8) && !c.finisher_ready(7));
        fire(&mut c, StickStrike, 7, G);
        let events = fire(&mut c, StickStrike, 8, G);
        assert!(events.contains(&CombatEvent::Finisher { card: StickStrike }));
        assert_eq!(damage_dealt(&events), [7]);
        // Guard Roll blocks 3 more; Drum Fill gains nothing extra.
        let mut c = fight(vec![DUMMY], &[GuardRoll]);
        fire(&mut c, GuardRoll, 8, G);
        assert_eq!(c.player().block, 7);
        let mut c = fight(vec![DUMMY], &[DrumFill]);
        let events = fire(&mut c, DrumFill, 8, P);
        assert!(events.contains(&CombatEvent::Finisher { card: DrumFill }));
        assert_eq!(c.fill_bonus(), Some(5));
    }

    #[test]
    fn any_miss_before_slot_8_rules_out_the_finisher() {
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        c.miss_slot(3);
        let events = fire(&mut c, StickStrike, 8, G);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::Finisher { .. }))
        );
        assert_eq!(damage_dealt(&events), [4]);
        let mut c = fight(vec![EnemySpec::skeleton([2, 6]), DUMMY], &[StickStrike]);
        answer(&mut c, 2, MISS);
        assert!(!c.finisher_ready(8));
        // A rest is not a Miss.
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 8, G)), [7]);
    }

    #[test]
    fn an_enemy_note_on_slot_8_leaves_no_finisher_until_it_is_pushed_off() {
        let mut c = fight(vec![EnemySpec::skeleton([4, 8])], &[KickDrum, StickStrike]);
        assert_eq!(c.fire(1, 8, G), Err(FireError::NotOpen));
        fire(&mut c, KickDrum, 5, G); // stagger: the Strike on 8 is pushed off
        assert!(c.is_open(8));
        let events = fire(&mut c, StickStrike, 8, G);
        assert!(events.contains(&CombatEvent::Finisher { card: StickStrike }));
    }

    // combat FR-018..FR-020

    #[test]
    fn groove_rises_on_a_clean_round_with_a_card_and_falls_on_a_miss() {
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        fire(&mut c, StickStrike, 1, G);
        c.finish_round();
        assert_eq!(c.groove().tier(), 2);
        fire(&mut c, StickStrike, 1, G);
        c.miss_slot(2);
        c.finish_round();
        assert_eq!(c.groove().tier(), 1);
    }

    #[test]
    fn a_round_with_no_card_fired_does_not_raise_groove() {
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        fire(&mut c, StickStrike, 1, G);
        c.finish_round();
        let events = c.finish_round();
        assert!(events.contains(&CombatEvent::GrooveSettled { tier: 1 }));
    }

    #[test]
    fn losing_hp_resets_groove_and_absorbed_damage_does_not() {
        let mut c = fight(vec![EnemySpec::skeleton([2, 6]), DUMMY], &[GuardRoll]);
        for _ in 0..2 {
            fire(&mut c, GuardRoll, 1, P);
            answer(&mut c, 2, PERFECT);
            answer(&mut c, 6, PERFECT);
            c.finish_round();
        }
        assert_eq!(c.groove().tier(), 3);
        fire(&mut c, GuardRoll, 1, G); // 4 block
        answer(&mut c, 2, GOOD); // 2, absorbed
        c.finish_round();
        assert_eq!(c.groove().tier(), 4);
        fire(&mut c, GuardRoll, 1, G);
        answer(&mut c, 2, MISS); // 1 through: HP lost, not just a Miss
        c.finish_round();
        assert_eq!(c.groove().tier(), 1);
    }

    #[test]
    fn groove_adds_damage_to_every_attack_hit() {
        let mut c = fight(vec![DUMMY, DUMMY], &[StickStrike, SnareRoll]);
        fire(&mut c, StickStrike, 1, G);
        c.finish_round();
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 1, G)), [5]);
        assert_eq!(damage_dealt(&fire(&mut c, SnareRoll, 2, G)), [3, 3]);
    }

    #[test]
    fn gold_is_base_times_the_groove_tier() {
        let mut c = fight(vec![EnemySpec::skeleton([2, 6])], &[StickStrike]);
        fire(&mut c, StickStrike, 1, P);
        answer(&mut c, 2, PERFECT);
        c.finish_round();
        assert_eq!(c.groove().tier(), 2);
        assert_eq!(hp_of(&c, 0), Some(6));
        fire(&mut c, StickStrike, 1, G); // 4 + 1 = 5
        fire(&mut c, StickStrike, 3, G);
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    }

    // drummer-starter-deck FR-001..FR-004

    #[test]
    fn stick_strike_and_guard_roll_numbers() {
        let mut c = fight(vec![DUMMY], &[StickStrike, GuardRoll]);
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 1, G)), [4]);
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 2, P)), [6]);
        fire(&mut c, GuardRoll, 3, G);
        assert_eq!(c.player().block, 4);
        fire(&mut c, GuardRoll, 4, P);
        assert_eq!(c.player().block, 10);
    }

    #[test]
    fn a_downbeat_kick_staggers_and_pushes_later_notes_one_slot() {
        let mut c = fight(vec![EnemySpec::skeleton([2, 6])], &[KickDrum]);
        let events = fire(&mut c, KickDrum, 1, G);
        assert_eq!(damage_dealt(&events), [7]);
        assert!(events.contains(&CombatEvent::EnemyStaggered { enemy: EnemyId(0) }));
        assert!(c.enemy(EnemyId(0)).unwrap().staggered);
        assert_eq!(slots_of(&c), [(3, PENDING), (7, PENDING)]);
        assert!(c.is_open(2) && !c.is_open(3));
        // Slot 5 is a downbeat too; a Perfect Kick deals 9.
        let mut c = fight(vec![EnemySpec::skeleton([2, 6])], &[KickDrum]);
        assert_eq!(damage_dealt(&fire(&mut c, KickDrum, 5, P)), [9]);
        assert_eq!(
            slots_of(&c),
            [(2, PENDING), (7, PENDING)],
            "only later notes"
        );
    }

    #[test]
    fn a_pushed_note_past_slot_8_or_onto_a_note_is_removed() {
        let mut c = fight(vec![EnemySpec::skeleton([4, 8])], &[KickDrum]);
        let events = fire(&mut c, KickDrum, 1, G);
        assert!(events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert_eq!(slots_of(&c), [(5, PENDING), (8, REMOVED)]);
        // Onto another enemy's notes, on 3 and 7.
        let mut c = fight(
            vec![EnemySpec::skeleton([2, 6]), EnemySpec::skeleton([3, 7])],
            &[KickDrum],
        );
        fire(&mut c, KickDrum, 1, G);
        assert_eq!(
            slots_of(&c),
            [(2, REMOVED), (3, PENDING), (6, REMOVED), (7, PENDING)]
        );
    }

    #[test]
    fn notes_move_latest_first_so_neighbours_both_move() {
        let mut c = fight(vec![EnemySpec::skeleton([6, 7])], &[KickDrum]);
        fire(&mut c, KickDrum, 5, G);
        assert_eq!(slots_of(&c), [(7, PENDING), (8, PENDING)]);
    }

    #[test]
    fn a_kick_off_the_downbeat_deals_three_and_does_not_stagger() {
        let mut c = fight(vec![EnemySpec::skeleton([4, 8])], &[KickDrum]);
        let events = fire(&mut c, KickDrum, 3, G);
        assert_eq!(damage_dealt(&events), [3]);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::EnemyStaggered { .. }))
        );
        assert_eq!(slots_of(&c), [(4, PENDING), (8, PENDING)]);
        assert_eq!(damage_dealt(&fire(&mut c, KickDrum, 2, P)), [5]);
    }

    #[test]
    fn a_kick_that_kills_does_not_stagger() {
        let mut c = fight(
            vec![EnemySpec::skeleton([4, 8]), DUMMY],
            &[StickStrike, KickDrum],
        );
        fire(&mut c, StickStrike, 1, P);
        fire(&mut c, StickStrike, 2, P); // 2 left
        let events = fire(&mut c, KickDrum, 5, G);
        assert!(events.contains(&CombatEvent::EnemyDied { enemy: EnemyId(0) }));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::EnemyStaggered { .. }))
        );
    }

    #[test]
    fn the_bat_opening_follows_its_swoops() {
        let c = fight(vec![EnemySpec::bat(0), DUMMY], &[]);
        assert_eq!(c.bat_opening(EnemyId(0)), [3, 7]);
        assert!(c.bat_opening(EnemyId(1)).is_empty(), "only a Bat");
        assert!(c.airborne(EnemyId(0), 1) && !c.airborne(EnemyId(0), 3));
        assert!(!c.airborne(EnemyId(1), 1));
        let c = fight(vec![EnemySpec::bat(1)], &[]);
        assert_eq!(c.bat_opening(EnemyId(0)), [2, 6]);
    }

    #[test]
    fn a_counter_always_hits_the_bat() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[]);
        answer(&mut c, 2, PERFECT);
        assert_eq!(hp_of(&c, 0), Some(4));
    }

    #[test]
    fn snare_roll_hits_every_enemy_including_an_airborne_bat() {
        let mut c = fight(vec![EnemySpec::bat(0), DUMMY], &[SnareRoll]);
        assert_eq!(damage_dealt(&fire(&mut c, SnareRoll, 1, G)), [2, 2]);
        assert_eq!(damage_dealt(&fire(&mut c, SnareRoll, 3, P)), [3, 3]);
    }

    #[test]
    fn drum_fill_adds_three_or_five_to_the_next_attack_only() {
        let mut c = fight(vec![DUMMY], &[DrumFill, StickStrike]);
        let events = fire(&mut c, DrumFill, 1, G);
        assert!(events.contains(&CombatEvent::EvadeGained));
        assert!(c.player().evade);
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 2, G)), [7]);
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 3, G)), [4]);
        fire(&mut c, DrumFill, 4, P);
        assert_eq!(damage_dealt(&fire(&mut c, StickStrike, 5, G)), [9]);
    }

    #[test]
    fn the_fill_bonus_is_used_up_by_a_missed_attack_and_applies_to_each_snare_hit() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[DrumFill, StickStrike]);
        fire(&mut c, DrumFill, 1, G);
        fire(&mut c, StickStrike, 4, G); // airborne: miss
        assert_eq!(c.fill_bonus(), None);
        let mut c = fight(vec![DUMMY, DUMMY], &[DrumFill, SnareRoll]);
        fire(&mut c, DrumFill, 1, G);
        assert_eq!(damage_dealt(&fire(&mut c, SnareRoll, 2, G)), [5, 5]);
    }

    #[test]
    fn a_second_drum_fill_replaces_the_bonus() {
        let mut c = fight(vec![DUMMY], &[DrumFill, StickStrike]);
        fire(&mut c, DrumFill, 1, P);
        fire(&mut c, DrumFill, 2, G);
        assert_eq!(c.fill_bonus(), Some(3));
    }
}
