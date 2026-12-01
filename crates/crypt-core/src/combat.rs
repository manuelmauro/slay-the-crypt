//! Turn-based combat: composing a measure on the staff, then performing it
//! note by note (combat, pure-beat-stepped-combat-core).

use std::collections::VecDeque;

use crate::card::{self, Card, CardColor};
use crate::content::Room;
use crate::enemy::{Enemy, EnemyId, EnemyKind, Move};
use crate::groove::Groove;
use crate::rng::SplitMix64;

/// Slots on the staff: two measures of quarter notes (combat FR-004).
pub const SLOTS: u8 = 8;
/// Cards in a full hand (combat FR-005).
pub const HAND_SIZE: usize = 5;
/// Damage a Perfect parry deals back (combat FR-012).
pub const COUNTER_DAMAGE: u32 = 2;
/// What a finisher adds to its card's damage or block (combat FR-023).
pub const FINISHER_BONUS: u32 = 3;

/// A graded press (beat-and-timing FR-006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Perfect,
    Good,
}

/// How a note was played (beat-and-timing FR-006, FR-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judgement {
    Hit(Grade),
    Miss,
}

/// A direction along the row, for targeting (combat FR-008).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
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

/// The two halves of a turn (combat FR-003).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Composing,
    Performing,
}

/// Why a placement was refused (combat FR-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceError {
    NotComposing,
    NoSuchCard,
    OffStaff,
    Overlaps,
    OnEnemyNote,
    NotOnABeat,
    /// Rimshot off an off-beat (drummer-starter-deck FR-006).
    NotOffBeat,
    /// Cymbal Choke not right before an enemy note (drummer-starter-deck FR-009).
    NotBeforeEnemyNote,
    /// Backbeat off beats 2 and 4 (card-rewards FR-008).
    NotOnTheBackbeat,
}

/// A card placed on the staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub card: Card,
    /// The hand place it came from, which it returns to (combat FR-009).
    pub place: usize,
    /// The first slot it covers, 1 to 8.
    pub start: u8,
    pub target: Option<EnemyId>,
    pub failed: bool,
    pub resolved: bool,
    /// The worst grade among its notes played so far.
    worst: Option<Grade>,
}

impl Placement {
    /// The slots holding its notes.
    pub fn note_slots(&self) -> impl Iterator<Item = u8> + '_ {
        self.card
            .pattern()
            .iter()
            .enumerate()
            .filter(|(_, note)| **note)
            .map(|(i, _)| self.start + i as u8)
    }

    /// Whether it covers `slot`, as a note or a rest.
    pub fn covers(&self, slot: u8) -> bool {
        (self.start..self.start + self.card.length()).contains(&slot)
    }
}

/// Whose note it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The player's, belonging to the placement at this index.
    Player(usize),
    Enemy(EnemyId, Move),
}

/// The key that answers a note (combat FR-010): a player note is hit with
/// its card's colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKey {
    Hit(CardColor),
    Parry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteState {
    Pending,
    Played(Grade),
    Missed,
    /// A note of a failed card after its Miss: never judged (combat FR-011).
    Skipped,
    /// An unparryable enemy note that has happened (basement-enemies FR-003).
    Landed,
    /// Taken off the staff by a stagger or a death.
    Removed,
}

/// A note on the staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub slot: u8,
    pub owner: Owner,
    pub state: NoteState,
}

impl Note {
    pub fn is_pending(&self) -> bool {
        self.state == NoteState::Pending
    }
}

/// Everything that happened, in order, for presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CombatEvent {
    TurnBegan {
        turn: u32,
    },
    Reshuffled,
    CardResolved {
        card: Card,
        grade: Grade,
    },
    /// The last card of a clean measure (combat FR-023).
    Finisher {
        card: Card,
    },
    CardFailed {
        card: Card,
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
    /// An enemy note taken off the staff by a stagger.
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
    /// HP lost directly, past block and evade (card-rewards FR-013).
    HpLost {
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
    /// The player answered the boss's call (basement-enemies FR-006).
    CallAnswered {
        enemy: EnemyId,
    },
    /// The player did not: a drum solo follows.
    CallUnanswered {
        enemy: EnemyId,
    },
}

/// One room's fight.
#[derive(Clone, Debug)]
pub struct Combat {
    player: Player,
    /// Living enemies, left to right (combat FR-001).
    enemies: Vec<Enemy>,
    /// The five hand places (combat FR-005).
    hand: [Option<Card>; HAND_SIZE],
    placements: Vec<Placement>,
    notes: Vec<Note>,
    /// Top of the pile first.
    draw: VecDeque<Card>,
    discard: Vec<Card>,
    rng: SplitMix64,
    groove: Groove,
    turn: u32,
    phase: Phase,
    /// Drum Fill's bonus (drummer-starter-deck FR-004).
    fill: Option<u32>,
    /// Ghost Note's bonus: the slot the boosted card starts on, and the
    /// bonus (drummer-starter-deck FR-007).
    ghost: Option<(u8, u32)>,
    /// Sidestick's counter bonus (card-rewards FR-015).
    counter: Option<u32>,
    /// Lock In this measure: `Some(true)` if it resolved Perfect
    /// (card-rewards FR-011).
    lock: Option<bool>,
    /// Whether a judged note was Missed this measure (combat FR-018).
    missed: bool,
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
            placements: Vec::new(),
            notes: Vec::new(),
            draw: draw.into(),
            discard: Vec::new(),
            rng,
            groove: Groove::default(),
            turn: 0,
            phase: Phase::Composing,
            fill: None,
            ghost: None,
            counter: None,
            lock: None,
            missed: false,
            lost_hp: false,
            base_gold: room.base_gold,
            outcome: None,
        };
        combat.begin_turn(&mut Vec::new());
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

    /// The hand's five places, keyed 1 to 5 (combat FR-005, FR-009).
    pub fn hand(&self) -> &[Option<Card>; HAND_SIZE] {
        &self.hand
    }

    /// The cards in hand, in place order.
    pub fn cards_in_hand(&self) -> Vec<Card> {
        self.hand.iter().flatten().copied().collect()
    }

    pub fn placements(&self) -> &[Placement] {
        &self.placements
    }

    /// The staff's notes, in no particular order; each knows its slot.
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// The key that plays `note`, or `None` for a note nobody answers.
    pub fn key_of(&self, note: &Note) -> Option<NoteKey> {
        match note.owner {
            Owner::Player(p) => Some(NoteKey::Hit(self.placements[p].card.color())),
            Owner::Enemy(_, m) => m.parryable().then_some(NoteKey::Parry),
        }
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

    /// The current turn, from 1.
    pub fn turn(&self) -> u32 {
        self.turn
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn fill_bonus(&self) -> Option<u32> {
        self.fill
    }

    /// Sidestick's counter bonus this measure (card-rewards FR-015).
    pub fn counter_bonus(&self) -> Option<u32> {
        self.counter
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Whether the card at placement `index` would be a finisher if it
    /// resolved now (combat FR-023).
    pub fn finisher_ready(&self, index: usize) -> bool {
        let last = self.placements.iter().map(|p| p.start).max();
        !self.missed && self.placements.get(index).map(|p| p.start) == last
    }

    /// Whether any note still waits to be judged.
    pub fn has_pending_notes(&self) -> bool {
        self.notes.iter().any(Note::is_pending)
    }

    /// The two slots after a Bat's Swoop, when it is on the ground
    /// (basement-enemies FR-001).
    pub fn bat_opening(&self, id: EnemyId) -> Option<[u8; 2]> {
        if self.enemy(id)?.kind != EnemyKind::Bat {
            return None;
        }
        self.notes
            .iter()
            .find(|n| n.owner == Owner::Enemy(id, Move::Swoop) && n.state != NoteState::Removed)
            .map(|n| [n.slot + 1, n.slot + 2])
    }

    // Turns (combat FR-003..FR-006, FR-014).

    fn begin_turn(&mut self, events: &mut Vec<CombatEvent>) {
        self.turn += 1;
        self.phase = Phase::Composing;
        self.placements.clear();
        self.ghost = None;
        self.missed = false;
        self.lost_hp = false;
        events.push(CombatEvent::TurnBegan { turn: self.turn });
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
                e.notes().into_iter().map(|(slot, m)| Note {
                    slot,
                    owner: Owner::Enemy(e.id, m),
                    state: NoteState::Pending,
                })
            })
            .collect();
        self.write_reactive();
    }

    /// Whether `note` belongs to an enemy whose notes follow the staff
    /// (basement-enemies FR-005).
    fn is_reactive(&self, note: &Note) -> bool {
        matches!(note.owner, Owner::Enemy(id, _) if self.enemy(id).is_some_and(Enemy::is_reactive))
    }

    /// basement-enemies FR-005: each Echo Wisp's Echo goes on the first slot
    /// after the player's first note that holds no note, or the first free
    /// slot of the staff when the player has placed none. Written again after
    /// every placement and removal while composing.
    fn write_reactive(&mut self) {
        let reactive: Vec<bool> = self.notes.iter().map(|n| self.is_reactive(n)).collect();
        let mut i = 0;
        self.notes.retain(|_| {
            i += 1;
            !reactive[i - 1]
        });
        let first = self
            .placements
            .iter()
            .flat_map(|p| p.note_slots().collect::<Vec<_>>())
            .min();
        // The first note's own slot is taken, so searching from it is the
        // same as searching after it.
        let from = first.unwrap_or(1);
        let wisps: Vec<EnemyId> = self
            .enemies
            .iter()
            .filter(|e| e.is_reactive())
            .map(|e| e.id)
            .collect();
        for id in wisps {
            let free = (from..=SLOTS).find(|&s| {
                !self
                    .placements
                    .iter()
                    .any(|p| p.note_slots().any(|n| n == s))
                    // Only written while composing, when nothing has been removed.
                    && !self.notes.iter().any(|n| n.slot == s)
            });
            if let Some(slot) = free {
                self.notes.push(Note {
                    slot,
                    owner: Owner::Enemy(id, Move::Echo),
                    state: NoteState::Pending,
                });
            }
        }
    }

    /// Ends a performed measure and begins the next turn (combat FR-006, FR-014).
    pub fn finish_turn(&mut self) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        if self.phase != Phase::Performing || self.outcome.is_some() {
            return events;
        }
        // combat FR-014: a boss's call is settled first.
        self.settle_calls(&mut events);
        if self.outcome.is_some() {
            return events;
        }
        if self.player.block > 0 || self.player.evade {
            self.player.block = 0;
            self.player.evade = false;
            events.push(CombatEvent::DefenceExpired);
        }
        self.fill = None;
        self.counter = None;
        let before = self.groove;
        self.groove.settle(!self.missed, self.lost_hp);
        // card-rewards FR-011: Lock In holds the tier, or raises it if Perfect.
        match self.lock.take() {
            Some(true) => self.groove = before.raised(),
            Some(false) => self.groove = self.groove.max(before),
            None => {}
        }
        events.push(CombatEvent::GrooveSettled {
            tier: self.groove.tier(),
        });
        self.discard
            .extend(self.hand.iter_mut().filter_map(Option::take));
        self.discard.extend(self.placements.iter().map(|p| p.card));
        for e in &mut self.enemies {
            e.next_turn();
        }
        self.begin_turn(&mut events);
        events
    }

    /// Where the boss's call must be answered this turn
    /// (basement-enemies FR-006).
    pub fn answer_slots(&self) -> Vec<u8> {
        self.enemies.iter().flat_map(Enemy::answer_slots).collect()
    }

    /// basement-enemies FR-006: the call is answered by played player notes
    /// on exactly its answer slots among 5 to 8.
    fn settle_calls(&mut self, events: &mut Vec<CombatEvent>) {
        let mut played: Vec<u8> = self
            .notes
            .iter()
            .filter(|n| {
                matches!(n.owner, Owner::Player(_))
                    && matches!(n.state, NoteState::Played(_))
                    && n.slot > crate::enemy::ANSWER_OFFSET
            })
            .map(|n| n.slot)
            .collect();
        played.sort_unstable();
        let bosses: Vec<Enemy> = self
            .enemies
            .iter()
            .filter(|e| !e.answer_slots().is_empty())
            .copied()
            .collect();
        for boss in bosses {
            if self.outcome.is_some() {
                return;
            }
            if boss.answer_slots() == played {
                events.push(CombatEvent::CallAnswered { enemy: boss.id });
                self.damage_enemy(boss.id, crate::enemy::ANSWER_DAMAGE, events);
            } else {
                events.push(CombatEvent::CallUnanswered { enemy: boss.id });
                self.damage_player(boss.id, boss.solo_damage(), events);
            }
        }
    }

    // Composing (combat FR-007..FR-009).

    /// Whether the card in hand place `index` could be placed starting at `start`.
    pub fn check_place(&self, index: usize, start: u8) -> Result<(), PlaceError> {
        if self.phase != Phase::Composing || self.outcome.is_some() {
            return Err(PlaceError::NotComposing);
        }
        let card = self
            .hand
            .get(index)
            .copied()
            .flatten()
            .ok_or(PlaceError::NoSuchCard)?;
        let end = start + card.length() - 1;
        if start < 1 || end > SLOTS {
            return Err(PlaceError::OffStaff);
        }
        if card.starts_on_a_beat() && start.is_multiple_of(2) {
            return Err(PlaceError::NotOnABeat);
        }
        if card.on_an_off_beat() && !start.is_multiple_of(2) {
            return Err(PlaceError::NotOffBeat);
        }
        if card.on_the_backbeat() && start != 3 && start != 7 {
            return Err(PlaceError::NotOnTheBackbeat);
        }
        if card.before_an_enemy_note()
            && !self
                .notes
                .iter()
                .any(|n| n.slot == start + 1 && matches!(n.owner, Owner::Enemy(..)))
        {
            return Err(PlaceError::NotBeforeEnemyNote);
        }
        if (start..=end).any(|s| self.placements.iter().any(|p| p.covers(s))) {
            return Err(PlaceError::Overlaps);
        }
        let probe = Placement {
            card,
            place: index,
            start,
            target: None,
            failed: false,
            resolved: false,
            worst: None,
        };
        if probe.note_slots().any(|s| {
            self.notes
                .iter()
                .any(|n| n.slot == s && !self.is_reactive(n))
        }) {
            return Err(PlaceError::OnEnemyNote);
        }
        Ok(())
    }

    /// Places the card in hand place `index` from slot `start`, aimed at the
    /// leftmost enemy if it takes a target. Returns its placement index.
    pub fn place(&mut self, index: usize, start: u8) -> Result<usize, PlaceError> {
        self.check_place(index, start)?;
        let Some(card) = self.hand[index].take() else {
            return Err(PlaceError::NoSuchCard);
        };
        self.placements.push(Placement {
            card,
            place: index,
            start,
            target: card
                .has_target()
                .then(|| self.enemies.first().map(|e| e.id))
                .flatten(),
            failed: false,
            resolved: false,
            worst: None,
        });
        self.write_reactive();
        Ok(self.placements.len() - 1)
    }

    /// Takes a placed card back into its own hand place (combat FR-009).
    pub fn unplace(&mut self, index: usize) -> bool {
        if self.phase != Phase::Composing || index >= self.placements.len() {
            return false;
        }
        let p = self.placements.remove(index);
        self.hand[p.place] = Some(p.card);
        self.write_reactive();
        true
    }

    /// The first slot of the card placed from hand place `place`, if it is on
    /// the staff.
    pub fn placed_from(&self, place: usize) -> Option<u8> {
        self.placements
            .iter()
            .find(|p| p.place == place)
            .map(|p| p.start)
    }

    /// The placement covering `slot`, if any.
    pub fn placement_at(&self, slot: u8) -> Option<usize> {
        self.placements.iter().position(|p| p.covers(slot))
    }

    /// Moves a placed card's target along the row, without wrapping.
    pub fn retarget(&mut self, index: usize, side: Side) {
        if self.phase != Phase::Composing {
            return;
        }
        let Some(target) = self.placements.get(index).and_then(|p| p.target) else {
            return;
        };
        let Some(i) = self.enemies.iter().position(|e| e.id == target) else {
            return;
        };
        let next = match side {
            Side::Left => i.checked_sub(1),
            Side::Right => Some(i + 1),
        };
        if let Some(e) = next.and_then(|n| self.enemies.get(n)) {
            self.placements[index].target = Some(e.id);
        }
    }

    /// Ends composing: the placed cards' notes join the staff (combat FR-009).
    pub fn perform(&mut self) {
        if self.phase != Phase::Composing || self.outcome.is_some() {
            return;
        }
        for (i, p) in self.placements.iter().enumerate() {
            for slot in p.note_slots() {
                self.notes.push(Note {
                    slot,
                    owner: Owner::Player(i),
                    state: NoteState::Pending,
                });
            }
        }
        self.notes.sort_by_key(|n| n.slot);
        self.phase = Phase::Performing;
    }

    // Performing (combat FR-010..FR-013).

    /// Judges the note at `index`. An unparryable enemy note lands whatever
    /// the judgement.
    pub fn judge(&mut self, index: usize, judgement: Judgement) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        if self.phase != Phase::Performing
            || self.outcome.is_some()
            || !self.notes.get(index).is_some_and(Note::is_pending)
        {
            return events;
        }
        let note = self.notes[index];
        match note.owner {
            Owner::Player(card) => match judgement {
                Judgement::Miss => {
                    self.notes[index].state = NoteState::Missed;
                    self.missed = true;
                    self.fail_card(card, &mut events);
                }
                Judgement::Hit(grade) => {
                    self.notes[index].state = NoteState::Played(grade);
                    let p = &mut self.placements[card];
                    if p.worst != Some(Grade::Good) {
                        p.worst = Some(grade);
                    }
                    let last = !self
                        .notes
                        .iter()
                        .any(|n| n.owner == Owner::Player(card) && n.is_pending());
                    if last {
                        self.resolve_card(card, note.slot, &mut events);
                    }
                }
            },
            Owner::Enemy(id, by) => {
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
                        // card-rewards FR-015: a counter bonus adds to what
                        // any parry deals back.
                        let bonus = self.counter.unwrap_or(0);
                        if grade == Grade::Perfect {
                            self.damage_enemy(id, COUNTER_DAMAGE + bonus, &mut events);
                        } else {
                            self.damage_player(id, damage / 2, &mut events);
                            if bonus > 0 && self.outcome.is_none() {
                                self.damage_enemy(id, bonus, &mut events);
                            }
                        }
                    }
                    Judgement::Miss => {
                        self.notes[index].state = NoteState::Missed;
                        self.missed = true;
                        self.damage_player(id, damage, &mut events);
                    }
                }
            }
        }
        events
    }

    /// combat FR-011: a Miss fails its own card, and only that card.
    fn fail_card(&mut self, card: usize, events: &mut Vec<CombatEvent>) {
        let p = &mut self.placements[card];
        p.failed = true;
        events.push(CombatEvent::CardFailed { card: p.card });
        // drummer-starter-deck FR-007: a boosted card that fails loses the bonus.
        let start = p.start;
        if self.ghost.is_some_and(|(s, _)| s == start) {
            self.ghost = None;
        }
        for n in &mut self.notes {
            if n.owner == Owner::Player(card) && n.is_pending() {
                n.state = NoteState::Skipped;
            }
        }
        if self.placements[card].card == Card::Push {
            self.lose_hp(card::PUSH_BACKFIRE, events);
        }
    }

    /// card-rewards FR-013: HP lost past block and evade.
    fn lose_hp(&mut self, amount: u32, events: &mut Vec<CombatEvent>) {
        self.player.hp = self.player.hp.saturating_sub(amount);
        self.lost_hp = true;
        events.push(CombatEvent::HpLost { amount });
        if self.player.hp == 0 {
            self.outcome = Some(Outcome::Defeated);
            events.push(CombatEvent::PlayerDefeated);
        }
    }

    fn resolve_card(&mut self, index: usize, slot: u8, events: &mut Vec<CombatEvent>) {
        let finisher = self.finisher_ready(index);
        let p = &mut self.placements[index];
        p.resolved = true;
        let p = *p;
        let grade = p.worst.unwrap_or(Grade::Good);
        events.push(CombatEvent::CardResolved {
            card: p.card,
            grade,
        });
        if finisher {
            events.push(CombatEvent::Finisher { card: p.card });
        }
        // drummer-starter-deck FR-007: a ghost bonus for the card on its slot.
        let ghost = match self.ghost {
            Some((start, bonus)) if start == p.start => {
                self.ghost = None;
                bonus
            }
            _ => 0,
        };
        let extra = if finisher { FINISHER_BONUS } else { 0 } + ghost;
        let perfect = grade == Grade::Perfect;
        match p.card {
            Card::StickStrike
            | Card::KickDrum
            | Card::Rimshot
            | Card::Breath
            | Card::Backbeat
            | Card::Crescendo
            | Card::Upstroke
            | Card::Push
            | Card::Clave
            | Card::Cowbell => self.attack(p, slot, perfect, extra, events),
            Card::GhostNote => {
                let bonus = if perfect {
                    card::GHOST_BONUS_PERFECT
                } else {
                    card::GHOST_BONUS
                };
                self.ghost = Some((p.start + 1, bonus));
            }
            Card::CymbalChoke => self.choke(p.start + 1, perfect, events),
            Card::GuardRoll | Card::SteadyHands | Card::CrossStick => {
                let amount = self.block_of(p.card, slot, perfect) + extra;
                self.player.block += amount;
                events.push(CombatEvent::BlockGained { amount });
            }
            Card::LockIn => self.lock = Some(perfect || self.lock == Some(true)),
            Card::Sidestick => {
                self.counter = Some(if perfect {
                    card::SIDESTICK_BONUS_PERFECT
                } else {
                    card::SIDESTICK_BONUS
                });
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
                    self.damage_enemy(id, amount, events);
                    if self.outcome.is_some() {
                        return;
                    }
                }
            }
        }
    }

    /// The block a block card gains before bonuses (drummer-starter-deck
    /// FR-001, card-rewards FR-009, FR-017). `slot` is its last note's.
    fn block_of(&self, card: Card, slot: u8, perfect: bool) -> u32 {
        let tiers = u32::from(self.groove.tier() - 1);
        match card {
            Card::SteadyHands => {
                card::STEADY_BLOCK
                    + card::STEADY_PER_TIER * tiers
                    + if perfect { card::STEADY_PERFECT } else { 0 }
            }
            Card::CrossStick => {
                let to_come = self
                    .notes
                    .iter()
                    .filter(|n| {
                        n.slot > slot && n.is_pending() && matches!(n.owner, Owner::Enemy(..))
                    })
                    .count() as u32;
                to_come
                    * if perfect {
                        card::CROSS_STICK_BLOCK_PERFECT
                    } else {
                        card::CROSS_STICK_BLOCK
                    }
            }
            _ => card::GUARD_BLOCK + if perfect { card::GUARD_PERFECT } else { 0 },
        }
    }

    /// Every targeted Attack (drummer-starter-deck FR-001, FR-002, card-rewards
    /// FR-008..FR-016).
    fn attack(
        &mut self,
        p: Placement,
        slot: u8,
        perfect: bool,
        extra: u32,
        events: &mut Vec<CombatEvent>,
    ) {
        let fill = self.fill.take().unwrap_or(0);
        // combat FR-008: a dead target passes to the leftmost living enemy.
        let target = p
            .target
            .filter(|&id| self.enemy(id).is_some())
            .or_else(|| self.enemies.first().map(|e| e.id));
        let Some(target) = target else {
            return;
        };
        if self.airborne(target, slot) {
            events.push(CombatEvent::AttackMissed { enemy: target });
            return;
        }
        let downbeat = p.start == 1;
        let (base, bonus) = match p.card {
            Card::KickDrum if downbeat => (card::KICK_DOWNBEAT_DAMAGE, card::KICK_PERFECT),
            Card::KickDrum => (card::KICK_OFFBEAT_DAMAGE, card::KICK_PERFECT),
            Card::Rimshot => (card::RIMSHOT_DAMAGE, card::RIMSHOT_PERFECT),
            Card::Breath => (
                card::BREATH_DAMAGE + card::BREATH_PER_REST * self.empty_before(p.start),
                card::BREATH_PERFECT,
            ),
            Card::Backbeat => (
                card::BACKBEAT_DAMAGE + card::BACKBEAT_PER_TIER * u32::from(self.groove.tier() - 1),
                card::BACKBEAT_PERFECT,
            ),
            Card::Crescendo if self.missed => (card::CRESCENDO_DAMAGE, card::CRESCENDO_PERFECT),
            Card::Crescendo => (card::CRESCENDO_CLEAN_DAMAGE, card::CRESCENDO_PERFECT),
            Card::Upstroke => (card::UPSTROKE_DAMAGE, card::UPSTROKE_PERFECT),
            Card::Push => (card::PUSH_DAMAGE, card::PUSH_PERFECT),
            Card::Clave => (card::CLAVE_DAMAGE, card::CLAVE_PERFECT),
            Card::Cowbell => (card::COWBELL_DAMAGE, card::COWBELL_PERFECT),
            _ => (card::STRIKE_DAMAGE, card::STRIKE_PERFECT),
        };
        let amount =
            base + if perfect { bonus } else { 0 } + fill + self.groove.damage_bonus() + extra;
        let survived = self.damage_enemy(target, amount, events);
        let staggers = (p.card == Card::KickDrum && downbeat) || p.card == Card::Cowbell;
        if staggers && survived {
            self.stagger(target, slot, events);
        }
    }

    /// drummer-starter-deck FR-008: the empty slots right before `slot`, back
    /// to the nearest one holding a note or the start of the staff.
    fn empty_before(&self, slot: u8) -> u32 {
        (1..slot)
            .rev()
            .take_while(|&s| {
                !self
                    .notes
                    .iter()
                    .any(|n| n.slot == s && n.state != NoteState::Removed)
            })
            .count() as u32
    }

    /// drummer-starter-deck FR-009: the enemy note on `slot`, if it has not
    /// been judged, never happens; Perfect also deals its damage to its enemy.
    fn choke(&mut self, slot: u8, perfect: bool, events: &mut Vec<CombatEvent>) {
        let Some(i) = self
            .notes
            .iter()
            .position(|n| n.slot == slot && n.is_pending() && matches!(n.owner, Owner::Enemy(..)))
        else {
            return;
        };
        let Owner::Enemy(id, by) = self.notes[i].owner else {
            return;
        };
        self.notes[i].state = NoteState::Removed;
        events.push(CombatEvent::NoteRemoved { enemy: id });
        if perfect {
            self.damage_enemy(id, by.damage(), events);
        }
    }

    /// basement-enemies FR-001: a Bat is airborne except on its opening.
    fn airborne(&self, id: EnemyId, slot: u8) -> bool {
        let is_bat = self.enemy(id).is_some_and(|e| e.kind == EnemyKind::Bat);
        is_bat && !self.bat_opening(id).is_some_and(|o| o.contains(&slot))
    }

    /// drummer-starter-deck FR-002: the enemy's later notes move a beat later,
    /// or come off the staff.
    fn stagger(&mut self, id: EnemyId, after: u8, events: &mut Vec<CombatEvent>) {
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
            e.staggered = true;
        }
        events.push(CombatEvent::EnemyStaggered { enemy: id });
        let mut later: Vec<usize> = (0..self.notes.len())
            .filter(|&i| {
                let n = self.notes[i];
                matches!(n.owner, Owner::Enemy(e, _) if e == id) && n.is_pending() && n.slot > after
            })
            .collect();
        later.sort_by_key(|&i| std::cmp::Reverse(self.notes[i].slot));
        for i in later {
            let to = self.notes[i].slot + 2;
            let occupied = self
                .notes
                .iter()
                .enumerate()
                .any(|(j, n)| j != i && n.slot == to && n.state != NoteState::Removed);
            if to > SLOTS || occupied {
                self.notes[i].state = NoteState::Removed;
                events.push(CombatEvent::NoteRemoved { enemy: id });
            } else {
                self.notes[i].slot = to;
            }
        }
    }

    // Damage (combat FR-013, FR-015).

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
            if matches!(n.owner, Owner::Enemy(e, _) if e == id) && n.is_pending() {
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
        slot: 0,
    };

    /// Ten basic cards: four Stick Strikes, three Guard Rolls, a Kick Drum,
    /// a Snare Roll and a Drum Fill, in that order.
    const TEN: [Card; 10] = [
        StickStrike,
        StickStrike,
        StickStrike,
        StickStrike,
        GuardRoll,
        GuardRoll,
        GuardRoll,
        KickDrum,
        SnareRoll,
        DrumFill,
    ];

    fn room(enemies: Vec<EnemySpec>) -> Room {
        Room {
            name: "test",
            base_gold: 10,
            enemies,
        }
    }

    fn fight(enemies: Vec<EnemySpec>, order: &[Card]) -> Combat {
        Combat::with_draw_order(&room(enemies), order.to_vec(), 30)
    }

    const PERFECT: Judgement = Judgement::Hit(Grade::Perfect);
    const GOOD: Judgement = Judgement::Hit(Grade::Good);
    const MISS: Judgement = Judgement::Miss;

    /// Places the first copy of `card` in hand at `start`.
    fn put(c: &mut Combat, card: Card, start: u8) -> usize {
        let i = c
            .hand()
            .iter()
            .position(|&h| h == Some(card))
            .expect("in hand");
        c.place(i, start).expect("a valid placement")
    }

    /// Performs the measure, judging each note in time order with `judge`,
    /// which is given the note's slot. Returns every event.
    pub fn perform_with(c: &mut Combat, judge: impl Fn(u8) -> Judgement) -> Vec<CombatEvent> {
        c.perform();
        let mut events = Vec::new();
        while let Some(i) = (0..c.notes().len())
            .filter(|&i| c.notes()[i].is_pending())
            .min_by_key(|&i| c.notes()[i].slot)
        {
            if c.outcome().is_some() {
                break;
            }
            let slot = c.notes()[i].slot;
            events.extend(c.judge(i, judge(slot)));
        }
        events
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

    // combat FR-003..FR-006

    #[test]
    fn a_room_starts_composing_with_five_cards_and_the_enemy_notes() {
        let c = fight(vec![EnemySpec::bat(0), EnemySpec::skeleton(5)], &TEN);
        assert_eq!(c.turn(), 1);
        assert_eq!(c.phase(), Phase::Composing);
        assert_eq!(c.cards_in_hand().len(), 5);
        assert_eq!(c.draw_pile(), 5);
        let notes: Vec<_> = c.notes().iter().map(|n| (n.slot, n.owner)).collect();
        assert_eq!(
            notes,
            [
                (3, Owner::Enemy(EnemyId(0), Move::Swoop)),
                (5, Owner::Enemy(EnemyId(1), Move::Strike))
            ]
        );
    }

    #[test]
    fn a_shuffled_deck_depends_on_the_seed() {
        let deck = crate::card::starter_deck();
        let a = Combat::new(&room(vec![DUMMY]), deck.clone(), 30, 1);
        let b = Combat::new(&room(vec![DUMMY]), deck.clone(), 30, 1);
        assert_eq!(a.hand(), b.hand());
        let differs = (2..20)
            .any(|seed| Combat::new(&room(vec![DUMMY]), deck.clone(), 30, seed).hand() != a.hand());
        assert!(differs);
    }

    #[test]
    fn every_card_goes_to_the_discard_and_the_next_hand_is_drawn() {
        let mut c = fight(vec![DUMMY], &TEN);
        put(&mut c, StickStrike, 1);
        perform_with(&mut c, |_| GOOD);
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::TurnBegan { turn: 2 }));
        assert_eq!(c.phase(), Phase::Composing);
        assert_eq!(
            (c.cards_in_hand().len(), c.draw_pile(), c.discard_pile()),
            (5, 0, 5)
        );
        // Turn 3 reshuffles the ten cards.
        perform_with(&mut c, |_| GOOD);
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::Reshuffled));
        assert_eq!(
            (c.cards_in_hand().len(), c.draw_pile(), c.discard_pile()),
            (5, 5, 0)
        );
    }

    #[test]
    fn a_small_deck_draws_what_it_has() {
        let c = fight(vec![DUMMY], &[StickStrike, GuardRoll]);
        assert_eq!(
            c.hand(),
            &[Some(StickStrike), Some(GuardRoll), None, None, None]
        );
    }

    // combat FR-005, FR-009

    #[test]
    fn cards_keep_their_hand_places_and_return_to_them() {
        let mut c = fight(vec![DUMMY], &[StickStrike, GuardRoll, KickDrum]);
        let guard = c.place(1, 3).unwrap();
        assert_eq!(
            c.hand(),
            &[Some(StickStrike), None, Some(KickDrum), None, None]
        );
        assert_eq!(c.placed_from(1), Some(3));
        assert_eq!(c.placed_from(0), None);
        assert_eq!(
            c.check_place(1, 5),
            Err(PlaceError::NoSuchCard),
            "an empty place"
        );
        assert_eq!(c.place(1, 5), Err(PlaceError::NoSuchCard));
        c.place(2, 1).unwrap();
        assert!(c.unplace(guard));
        assert_eq!(
            c.hand(),
            &[Some(StickStrike), Some(GuardRoll), None, None, None]
        );
    }

    #[test]
    fn the_next_hand_fills_every_place_in_order() {
        let mut c = fight(vec![DUMMY], &TEN);
        c.place(1, 1).unwrap();
        perform_with(&mut c, |_| GOOD);
        c.finish_turn();
        // The second five cards of the deck list, in order.
        assert_eq!(
            c.cards_in_hand(),
            [GuardRoll, GuardRoll, KickDrum, SnareRoll, DrumFill]
        );
    }

    // combat FR-007

    #[test]
    fn placements_must_fit_the_staff() {
        let c = fight(vec![DUMMY], &[SnareRoll, KickDrum, StickStrike]);
        assert_eq!(c.check_place(0, 5), Ok(()));
        assert_eq!(c.check_place(0, 6), Err(PlaceError::OffStaff));
        assert_eq!(c.check_place(0, 0), Err(PlaceError::OffStaff));
        assert_eq!(c.check_place(2, 8), Ok(()));
        assert_eq!(c.check_place(9, 1), Err(PlaceError::NoSuchCard));
    }

    #[test]
    fn kick_drum_must_start_on_a_beat() {
        let c = fight(vec![DUMMY], &[KickDrum]);
        assert_eq!(c.check_place(0, 2), Err(PlaceError::NotOnABeat));
        assert_eq!(c.check_place(0, 3), Ok(()));
    }

    #[test]
    fn placements_cannot_overlap() {
        let mut c = fight(vec![DUMMY], &[GuardRoll, StickStrike, StickStrike]);
        put(&mut c, GuardRoll, 3);
        assert_eq!(c.check_place(1, 4), Err(PlaceError::Overlaps), "its rest");
        assert_eq!(c.check_place(1, 3), Err(PlaceError::Overlaps));
        assert_eq!(c.check_place(1, 5), Ok(()));
    }

    #[test]
    fn notes_cannot_sit_on_enemy_notes_but_rests_can() {
        let c = fight(vec![EnemySpec::skeleton(5)], &[StickStrike, GuardRoll]);
        assert_eq!(c.check_place(0, 5), Err(PlaceError::OnEnemyNote));
        assert_eq!(c.check_place(1, 4), Ok(()), "Guard Roll's rest on slot 5");
        assert_eq!(c.check_place(1, 5), Err(PlaceError::OnEnemyNote));
    }

    #[test]
    fn a_refused_card_stays_in_hand() {
        let mut c = fight(vec![DUMMY], &[KickDrum]);
        assert_eq!(c.place(0, 2), Err(PlaceError::NotOnABeat));
        assert_eq!(c.cards_in_hand(), [KickDrum]);
        assert!(c.placements().is_empty());
    }

    // combat FR-008, FR-009

    #[test]
    fn attacks_aim_at_the_leftmost_enemy_and_can_be_retargeted() {
        let mut c = fight(vec![DUMMY, DUMMY, DUMMY], &[StickStrike, GuardRoll]);
        let strike = put(&mut c, StickStrike, 1);
        let guard = put(&mut c, GuardRoll, 2);
        assert_eq!(c.placements()[strike].target, Some(EnemyId(0)));
        assert_eq!(c.placements()[guard].target, None);
        c.retarget(strike, Side::Left);
        assert_eq!(c.placements()[strike].target, Some(EnemyId(0)));
        c.retarget(strike, Side::Right);
        c.retarget(strike, Side::Right);
        c.retarget(strike, Side::Right);
        assert_eq!(c.placements()[strike].target, Some(EnemyId(2)));
        c.retarget(guard, Side::Right);
        assert_eq!(c.placements()[guard].target, None);
    }

    #[test]
    fn a_dead_target_passes_to_the_leftmost_enemy() {
        // A strike aimed at a living Skeleton hits it.
        let mut c = fight(vec![DUMMY, EnemySpec::skeleton(8)], &[StickStrike]);
        let strike = put(&mut c, StickStrike, 3);
        c.retarget(strike, Side::Right);
        let events = perform_with(&mut c, |_| PERFECT);
        assert!(
            events.contains(&CombatEvent::EnemyDamaged {
                enemy: EnemyId(1),
                amount: 9
            }),
            "6, and 3 as the finisher"
        );
        // Paired: the Kick kills it first, so the strike goes left.
        let mut c = fight(
            vec![DUMMY, EnemySpec::skeleton(8)],
            &[KickDrum, StickStrike],
        );
        let kick = put(&mut c, KickDrum, 1);
        c.retarget(kick, Side::Right);
        let strike = put(&mut c, StickStrike, 3);
        c.retarget(strike, Side::Right);
        let events = perform_with(&mut c, |_| PERFECT);
        assert!(events.contains(&CombatEvent::EnemyDied { enemy: EnemyId(1) }));
        assert_eq!(
            hp_of(&c, 0),
            Some(90),
            "the strike, a finisher, hit the Dummy"
        );
    }

    #[test]
    fn unplacing_returns_the_card_and_nothing_changes_once_performing() {
        let mut c = fight(vec![DUMMY], &[StickStrike, GuardRoll]);
        let i = put(&mut c, GuardRoll, 3);
        assert_eq!(c.placement_at(4), Some(i));
        assert_eq!(c.placement_at(5), None);
        assert!(c.unplace(i));
        assert_eq!(
            c.hand(),
            &[Some(StickStrike), Some(GuardRoll), None, None, None]
        );
        put(&mut c, StickStrike, 1);
        c.perform();
        assert_eq!(c.phase(), Phase::Performing);
        assert!(!c.unplace(0));
        assert_eq!(c.place(0, 4), Err(PlaceError::NotComposing));
        c.retarget(0, Side::Right);
    }

    // combat FR-011

    #[test]
    fn a_card_resolves_on_its_last_note_and_is_perfect_only_if_every_note_was() {
        let mut c = fight(vec![DUMMY], &[SnareRoll]);
        put(&mut c, SnareRoll, 1);
        let events = perform_with(&mut c, |s| if s == 3 { GOOD } else { PERFECT });
        assert!(events.contains(&CombatEvent::CardResolved {
            card: SnareRoll,
            grade: Grade::Good
        }));
        assert_eq!(damage_dealt(&events), [8], "5, and 3 as the finisher");
        let mut c = fight(vec![DUMMY], &[SnareRoll]);
        put(&mut c, SnareRoll, 1);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| PERFECT)), [10]);
    }

    #[test]
    fn a_miss_fails_only_its_own_card() {
        let mut c = fight(vec![DUMMY], &[StickStrike, GuardRoll, StickStrike]);
        put(&mut c, StickStrike, 1);
        put(&mut c, GuardRoll, 3);
        put(&mut c, StickStrike, 6);
        let events = perform_with(&mut c, |s| if s == 3 { MISS } else { GOOD });
        assert_eq!(damage_dealt(&events), [4, 4], "both strikes, no finisher");
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, CombatEvent::CardFailed { .. }))
                .collect::<Vec<_>>(),
            [&CombatEvent::CardFailed { card: GuardRoll }]
        );
        assert_eq!(c.player().block, 0);
        let failed: Vec<_> = c.placements().iter().map(|p| p.failed).collect();
        assert_eq!(failed, [false, true, false]);
    }

    #[test]
    fn a_miss_inside_a_card_fails_it_and_skips_its_other_notes() {
        let mut c = fight(vec![DUMMY], &[SnareRoll]);
        put(&mut c, SnareRoll, 1);
        c.perform();
        assert!(c.has_pending_notes());
        let at = |c: &Combat, slot| c.notes().iter().position(|n| n.slot == slot).unwrap();
        c.judge(at(&c, 1), PERFECT);
        let events = c.judge(at(&c, 2), MISS);
        assert_eq!(events, [CombatEvent::CardFailed { card: SnareRoll }]);
        let states: Vec<_> = c.notes().iter().map(|n| n.state).collect();
        assert_eq!(
            states,
            [
                NoteState::Played(Grade::Perfect),
                NoteState::Missed,
                NoteState::Skipped,
                NoteState::Skipped
            ]
        );
        // Skipped notes are never judged.
        assert!(c.judge(at(&c, 3), GOOD).is_empty());
        assert!(!c.has_pending_notes());
    }

    #[test]
    fn performing_twice_adds_the_notes_once() {
        let mut c = fight(vec![DUMMY], &[StickStrike]);
        put(&mut c, StickStrike, 1);
        c.perform();
        c.perform();
        assert_eq!(c.notes().len(), 1);
    }

    // combat FR-023

    #[test]
    fn the_last_card_of_a_clean_measure_is_a_finisher() {
        let mut c = fight(vec![DUMMY], &[StickStrike, StickStrike]);
        put(&mut c, StickStrike, 3);
        put(&mut c, StickStrike, 1);
        assert!(!c.finisher_ready(1), "slot 1 is not the last card");
        assert!(c.finisher_ready(0));
        let events = perform_with(&mut c, |_| GOOD);
        assert_eq!(damage_dealt(&events), [4, 7]);
        assert!(events.contains(&CombatEvent::Finisher { card: StickStrike }));
    }

    #[test]
    fn any_earlier_miss_rules_out_the_finisher() {
        // A missed parry before the last card.
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[StickStrike]);
        put(&mut c, StickStrike, 5);
        let events = perform_with(&mut c, |s| if s == 3 { MISS } else { GOOD });
        assert_eq!(damage_dealt(&events), [4]);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::Finisher { .. }))
        );
        // A failed last card: the card before it gets nothing either.
        let mut c = fight(vec![DUMMY], &[StickStrike, StickStrike]);
        put(&mut c, StickStrike, 1);
        put(&mut c, StickStrike, 3);
        let events = perform_with(&mut c, |s| if s == 3 { MISS } else { GOOD });
        assert_eq!(damage_dealt(&events), [4]);
    }

    #[test]
    fn a_miss_after_the_finisher_does_not_take_it_back() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[StickStrike]);
        put(&mut c, StickStrike, 1);
        let events = perform_with(&mut c, |s| if s == 5 { MISS } else { GOOD });
        assert_eq!(damage_dealt(&events), [7]);
        assert_eq!(c.player().hp, 25);
    }

    #[test]
    fn a_finishing_guard_roll_blocks_three_more_and_a_drum_fill_gains_nothing() {
        let mut c = fight(vec![DUMMY], &[GuardRoll]);
        put(&mut c, GuardRoll, 1);
        let events = perform_with(&mut c, |_| GOOD);
        assert!(events.contains(&CombatEvent::BlockGained { amount: 7 }));
        let mut c = fight(vec![DUMMY], &[DrumFill]);
        put(&mut c, DrumFill, 1);
        let events = perform_with(&mut c, |_| GOOD);
        assert!(events.contains(&CombatEvent::Finisher { card: DrumFill }));
        assert_eq!(c.fill_bonus(), Some(3));
        assert_eq!(c.player().block, 0);
    }

    #[test]
    fn a_failed_card_does_not_use_up_the_fill_bonus() {
        let mut c = fight(vec![DUMMY], &[DrumFill, StickStrike, StickStrike]);
        put(&mut c, DrumFill, 1);
        put(&mut c, StickStrike, 3);
        put(&mut c, StickStrike, 4);
        let events = perform_with(&mut c, |s| if s == 3 { MISS } else { GOOD });
        assert_eq!(
            damage_dealt(&events),
            [7],
            "4 + 3 from the fill, no finisher"
        );
    }

    // combat FR-012

    #[test]
    fn a_perfect_parry_prevents_the_hit_and_counters() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[GuardRoll]);
        let events = perform_with(&mut c, |_| PERFECT);
        assert!(events.contains(&CombatEvent::Parried {
            enemy: EnemyId(0),
            grade: Grade::Perfect
        }));
        assert_eq!(c.player().hp, 30);
        assert_eq!(hp_of(&c, 0), Some(6));
    }

    #[test]
    fn a_good_parry_halves_and_a_miss_lets_it_all_through() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[GuardRoll]);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.player().hp, 28, "5 / 2 rounds down to 2");
        assert_eq!(hp_of(&c, 0), Some(8));
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[GuardRoll]);
        perform_with(&mut c, |_| MISS);
        assert_eq!(c.player().hp, 25);
    }

    #[test]
    fn parrying_continues_after_a_card_fails() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[StickStrike]);
        put(&mut c, StickStrike, 1);
        perform_with(&mut c, |s| if s == 1 { MISS } else { PERFECT });
        assert_eq!(c.player().hp, 30);
        assert_eq!(hp_of(&c, 0), Some(6), "countered");
    }

    #[test]
    fn splat_cannot_be_parried_but_block_absorbs_it() {
        let mut c = fight(vec![EnemySpec::slime(1)], &[GuardRoll]);
        let events = perform_with(&mut c, |_| PERFECT);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::Parried { .. }))
        );
        assert_eq!(c.player().hp, 26);
        assert_eq!(c.notes()[0].state, NoteState::Landed);
        assert_eq!(c.key_of(&c.notes()[0]), None);
        let mut c = fight(vec![EnemySpec::slime(1)], &[GuardRoll]);
        put(&mut c, GuardRoll, 1);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.player().hp, 30);
        assert_eq!(
            c.player().block,
            3,
            "4 + 3 as the finisher, less the 4 of SPLAT"
        );
    }

    // combat FR-013

    #[test]
    fn a_dead_enemy_takes_its_notes_off_the_staff() {
        let mut c = fight(vec![DUMMY, EnemySpec::skeleton(7)], &[SnareRoll]);
        c.enemies[1].hp = 5;
        put(&mut c, SnareRoll, 1);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.notes().last().unwrap().state, NoteState::Removed);
        assert_eq!(c.player().hp, 30);
    }

    #[test]
    fn clearing_the_room_stops_the_turn() {
        let mut c = fight(vec![EnemySpec::skeleton(7)], &[StickStrike, StickStrike]);
        c.enemies[0].hp = 4;
        put(&mut c, StickStrike, 1);
        put(&mut c, StickStrike, 2);
        let events = perform_with(&mut c, |_| GOOD);
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 10 }));
        assert_eq!(events.last(), Some(&CombatEvent::RoomCleared { gold: 10 }));
        let pending = c.notes().iter().position(Note::is_pending).unwrap();
        assert!(c.judge(pending, GOOD).is_empty());
        assert!(c.finish_turn().is_empty());
    }

    #[test]
    fn defeat_ends_the_fight_at_once() {
        let mut c = Combat::with_draw_order(
            &room(vec![EnemySpec::skeleton(3), EnemySpec::skeleton(5)]),
            vec![GuardRoll],
            4,
        );
        let events = perform_with(&mut c, |_| MISS);
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
        assert_eq!(events.last(), Some(&CombatEvent::PlayerDefeated));
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, CombatEvent::EnemyStruck { .. }))
                .count(),
            1
        );
    }

    // combat FR-014..FR-017

    #[test]
    fn block_evade_and_fill_expire_at_the_end_of_the_measure() {
        let mut c = fight(vec![DUMMY], &[GuardRoll, DrumFill]);
        put(&mut c, GuardRoll, 1);
        put(&mut c, DrumFill, 3);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.player().block, 4);
        assert!(c.player().evade);
        assert_eq!(c.fill_bonus(), Some(3));
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::DefenceExpired));
        assert_eq!(c.player().block, 0);
        assert!(!c.player().evade);
        assert_eq!(c.fill_bonus(), None);
        perform_with(&mut c, |_| GOOD);
        assert!(!c.finish_turn().contains(&CombatEvent::DefenceExpired));
    }

    #[test]
    fn block_alone_expires_too() {
        let mut c = fight(vec![DUMMY], &[GuardRoll]);
        put(&mut c, GuardRoll, 1);
        perform_with(&mut c, |_| GOOD);
        assert!(c.finish_turn().contains(&CombatEvent::DefenceExpired));
    }

    #[test]
    fn evade_alone_expires_too() {
        let mut c = fight(vec![DUMMY], &[DrumFill]);
        put(&mut c, DrumFill, 1);
        perform_with(&mut c, |_| GOOD);
        assert!(c.finish_turn().contains(&CombatEvent::DefenceExpired));
    }

    #[test]
    fn evade_prevents_a_whole_hit_before_block() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[GuardRoll, DrumFill]);
        put(&mut c, GuardRoll, 1);
        put(&mut c, DrumFill, 3);
        perform_with(&mut c, |s| if s == 5 { MISS } else { GOOD });
        assert_eq!(c.player().hp, 30);
        assert_eq!(c.player().block, 4, "untouched");
        assert!(!c.player().evade);
    }

    #[test]
    fn a_good_parry_reduces_before_evade_and_a_perfect_one_saves_it() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[DrumFill]);
        put(&mut c, DrumFill, 1);
        perform_with(&mut c, |_| GOOD);
        assert!(!c.player().evade, "used on the halved hit");
        assert_eq!(c.player().hp, 30);
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[DrumFill]);
        put(&mut c, DrumFill, 1);
        perform_with(&mut c, |_| PERFECT);
        assert!(c.player().evade, "nothing got through");
    }

    #[test]
    fn evade_does_not_stack() {
        let mut c = fight(
            vec![EnemySpec::skeleton(5), EnemySpec::skeleton(7)],
            &[DrumFill, DrumFill],
        );
        put(&mut c, DrumFill, 1);
        put(&mut c, DrumFill, 3);
        perform_with(&mut c, |s| if s >= 5 { MISS } else { GOOD });
        assert_eq!(c.player().hp, 25, "the second Strike lands");
    }

    #[test]
    fn block_adds_up() {
        let mut c = fight(vec![DUMMY], &[GuardRoll, GuardRoll]);
        put(&mut c, GuardRoll, 1);
        put(&mut c, GuardRoll, 3);
        perform_with(&mut c, |s| if s == 1 { PERFECT } else { GOOD });
        assert_eq!(c.player().block, 13, "6 + 4, and 3 as the finisher");
    }

    // combat FR-018..FR-020

    #[test]
    fn groove_rises_on_a_clean_measure_and_falls_on_a_miss() {
        let mut c = fight(vec![DUMMY], &TEN);
        perform_with(&mut c, |_| GOOD);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 2, "an empty measure is clean");
        let first = c.hand()[0].unwrap();
        put(&mut c, first, 1);
        perform_with(&mut c, |_| MISS);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 1);
    }

    #[test]
    fn losing_hp_resets_groove_and_absorbed_damage_does_not() {
        let mut c = fight(vec![EnemySpec::slime(1)], &[GuardRoll, GuardRoll]);
        c.groove = Groove::default();
        c.groove.settle(true, false);
        perform_with(&mut c, |_| GOOD); // SPLAT for 4 lands
        c.finish_turn();
        assert_eq!(c.groove().tier(), 1);
        let mut c = fight(vec![EnemySpec::slime(1)], &[GuardRoll]);
        put(&mut c, GuardRoll, 1);
        perform_with(&mut c, |_| GOOD);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 2, "the SPLAT is not judged");
    }

    #[test]
    fn groove_adds_damage_to_every_attack_hit() {
        let mut c = fight(vec![DUMMY, DUMMY], &[StickStrike, SnareRoll, GuardRoll]);
        c.groove.settle(true, false);
        c.groove.settle(true, false);
        put(&mut c, StickStrike, 1);
        put(&mut c, SnareRoll, 3);
        put(&mut c, GuardRoll, 7);
        let events = perform_with(&mut c, |_| GOOD);
        assert_eq!(damage_dealt(&events), [6, 7, 7]);
    }

    #[test]
    fn gold_is_base_times_the_groove_tier() {
        let mut c = fight(vec![EnemySpec::skeleton(7)], &[StickStrike]);
        c.groove.settle(true, false);
        c.enemies[0].hp = 4;
        put(&mut c, StickStrike, 1);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    }

    // drummer-starter-deck FR-001

    #[test]
    fn stick_strike_and_guard_roll_numbers() {
        // A Drum Fill at the end takes the finisher, which adds nothing to it.
        let mut c = fight(
            vec![DUMMY],
            &[StickStrike, StickStrike, GuardRoll, GuardRoll, DrumFill],
        );
        put(&mut c, StickStrike, 1);
        put(&mut c, StickStrike, 2);
        put(&mut c, GuardRoll, 3);
        put(&mut c, GuardRoll, 5);
        put(&mut c, DrumFill, 7);
        let events = perform_with(
            &mut c,
            |s| if s % 2 == 0 || s == 5 { PERFECT } else { GOOD },
        );
        assert_eq!(damage_dealt(&events), [4, 6]);
        assert!(events.contains(&CombatEvent::BlockGained { amount: 4 }));
        assert!(events.contains(&CombatEvent::BlockGained { amount: 6 }));
    }

    // drummer-starter-deck FR-002

    #[test]
    fn a_downbeat_kick_staggers_and_pushes_later_notes_a_beat() {
        // A later card takes the finisher, so the Kick deals exactly 7.
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[KickDrum, StickStrike]);
        put(&mut c, KickDrum, 1);
        put(&mut c, StickStrike, 7);
        let events = perform_with(&mut c, |s| if s == 1 { GOOD } else { MISS });
        assert_eq!(damage_dealt(&events), [7]);
        assert!(events.contains(&CombatEvent::EnemyStaggered { enemy: EnemyId(0) }));
        assert!(c.enemies()[0].staggered);
        let strike = c
            .notes()
            .iter()
            .find(|n| matches!(n.owner, Owner::Enemy(..)))
            .unwrap();
        assert_eq!(strike.slot, 5);
    }

    #[test]
    fn a_pushed_note_past_the_measure_or_onto_a_note_is_removed() {
        let mut c = fight(vec![EnemySpec::skeleton(7)], &[KickDrum, StickStrike]);
        put(&mut c, KickDrum, 1);
        put(&mut c, StickStrike, 4);
        let events = perform_with(&mut c, |s| if s == 1 { GOOD } else { MISS });
        assert!(events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert_eq!(c.player().hp, 30);
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[KickDrum, StickStrike]);
        put(&mut c, KickDrum, 1);
        put(&mut c, StickStrike, 5);
        let events = perform_with(&mut c, |_| GOOD);
        assert!(events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::EnemyStruck { .. }))
        );
    }

    #[test]
    fn a_note_pushed_onto_slot_8_stays_on_the_staff() {
        let mut c = fight(vec![EnemySpec::skeleton(6)], &[KickDrum, StickStrike]);
        put(&mut c, KickDrum, 1);
        put(&mut c, StickStrike, 7);
        let events = perform_with(&mut c, |s| if s == 1 { GOOD } else { MISS });
        assert!(!events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert_eq!(c.player().hp, 25, "the Strike landed on slot 8");
    }

    #[test]
    fn a_kick_off_the_downbeat_deals_three_and_does_not_stagger() {
        // A later card takes the finisher, so the Kick deals exactly 3 + 2.
        let mut c = fight(vec![EnemySpec::skeleton(7)], &[KickDrum, StickStrike]);
        put(&mut c, KickDrum, 3);
        put(&mut c, StickStrike, 5);
        let events = perform_with(&mut c, |s| if s == 3 { PERFECT } else { MISS });
        assert_eq!(damage_dealt(&events), [5]);
        assert!(!c.enemies()[0].staggered);
        assert_eq!(c.player().hp, 25, "the Strike still lands");
    }

    #[test]
    fn a_kick_that_kills_does_not_stagger() {
        let mut c = fight(vec![EnemySpec::skeleton(7), DUMMY], &[KickDrum]);
        put(&mut c, KickDrum, 1);
        let events = perform_with(&mut c, |_| PERFECT);
        assert_eq!(damage_dealt(&events), [12], "7 + 2, and 3 as the finisher");
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::EnemyStaggered { .. }))
        );
    }

    // basement-enemies FR-001

    #[test]
    fn attacks_miss_an_airborne_bat_and_land_in_its_opening() {
        for (slot, lands) in [(1, false), (2, false), (4, true), (5, true), (6, false)] {
            let mut c = fight(vec![EnemySpec::bat(0), DUMMY], &[StickStrike]);
            put(&mut c, StickStrike, slot);
            let events = perform_with(&mut c, |_| GOOD);
            assert_eq!(!damage_dealt(&events).is_empty(), lands, "slot {slot}");
            assert_eq!(
                events.contains(&CombatEvent::AttackMissed { enemy: EnemyId(0) }),
                !lands
            );
        }
        let c = fight(vec![EnemySpec::bat(1)], &[]);
        assert_eq!(c.bat_opening(EnemyId(0)), Some([7, 8]));
    }

    #[test]
    fn a_counter_always_hits_the_bat() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[]);
        perform_with(&mut c, |_| PERFECT);
        assert_eq!(hp_of(&c, 0), Some(2));
    }

    #[test]
    fn only_a_bat_has_an_opening() {
        let c = fight(vec![EnemySpec::skeleton(3)], &[]);
        assert_eq!(c.bat_opening(EnemyId(0)), None);
        assert_eq!(c.bat_opening(EnemyId(5)), None);
    }

    // drummer-starter-deck FR-003, FR-004

    #[test]
    fn snare_roll_hits_every_enemy_including_an_airborne_bat() {
        let mut c = fight(vec![EnemySpec::bat(1), DUMMY], &[SnareRoll]);
        put(&mut c, SnareRoll, 1);
        let events = perform_with(&mut c, |_| PERFECT);
        assert_eq!(
            damage_dealt(&events),
            [10, 10],
            "5 + 2, and 3 as the finisher"
        );
        assert!(events.contains(&CombatEvent::EnemyDied { enemy: EnemyId(0) }));
    }

    #[test]
    fn drum_fill_adds_three_or_five_to_the_next_attack_only() {
        // A Guard Roll at the end takes the finisher.
        let mut c = fight(
            vec![DUMMY],
            &[DrumFill, StickStrike, StickStrike, GuardRoll],
        );
        put(&mut c, DrumFill, 1);
        put(&mut c, StickStrike, 3);
        put(&mut c, StickStrike, 4);
        put(&mut c, GuardRoll, 5);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [7, 4]);
        let mut c = fight(vec![DUMMY], &[DrumFill, StickStrike, GuardRoll]);
        put(&mut c, DrumFill, 1);
        put(&mut c, StickStrike, 3);
        put(&mut c, GuardRoll, 5);
        let events = perform_with(&mut c, |s| if s < 3 { PERFECT } else { GOOD });
        assert_eq!(damage_dealt(&events), [9]);
    }

    #[test]
    fn the_fill_bonus_is_used_up_by_a_missed_attack_and_applies_to_each_snare_hit() {
        let mut c = fight(vec![EnemySpec::bat(0)], &[DrumFill, StickStrike]);
        put(&mut c, DrumFill, 1);
        put(&mut c, StickStrike, 7);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.fill_bonus(), None);
        let mut c = fight(vec![DUMMY, DUMMY], &[DrumFill, SnareRoll, GuardRoll]);
        put(&mut c, DrumFill, 1);
        put(&mut c, SnareRoll, 3);
        put(&mut c, GuardRoll, 7);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [8, 8]);
    }

    #[test]
    fn a_second_drum_fill_replaces_the_bonus() {
        let mut c = fight(vec![DUMMY], &[DrumFill, DrumFill]);
        put(&mut c, DrumFill, 1);
        put(&mut c, DrumFill, 3);
        perform_with(&mut c, |s| if s < 3 { PERFECT } else { GOOD });
        assert_eq!(c.fill_bonus(), Some(3));
    }

    // drummer-starter-deck FR-006..FR-009: the positional cards. Each has a
    // paired test: one card moved by one slot, opposite outcome.

    #[test]
    fn rimshot_sits_only_on_an_off_beat_and_deals_six() {
        let c = fight(vec![DUMMY], &[Rimshot]);
        assert_eq!(c.check_place(0, 2), Ok(()));
        assert_eq!(c.check_place(0, 3), Err(PlaceError::NotOffBeat));
        let mut c = fight(vec![DUMMY], &[Rimshot, StickStrike]);
        put(&mut c, Rimshot, 2);
        put(&mut c, StickStrike, 4); // takes the finisher
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [6, 7]);
        let mut c = fight(vec![DUMMY], &[Rimshot, StickStrike]);
        put(&mut c, Rimshot, 2);
        put(&mut c, StickStrike, 4);
        let events = perform_with(&mut c, |s| if s == 2 { PERFECT } else { GOOD });
        assert_eq!(damage_dealt(&events), [9, 7]);
    }

    #[test]
    fn ghost_note_boosts_only_the_card_on_the_next_slot() {
        let order = [GhostNote, StickStrike, StickStrike];
        let mut c = fight(vec![DUMMY], &order);
        put(&mut c, GhostNote, 1);
        put(&mut c, StickStrike, 2);
        put(&mut c, StickStrike, 5);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [6, 7]);
        // Paired: one slot of gap, no bonus.
        let mut c = fight(vec![DUMMY], &order);
        put(&mut c, GhostNote, 1);
        put(&mut c, StickStrike, 3);
        put(&mut c, StickStrike, 5);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [4, 7]);
        // A Perfect Ghost Note gives +4.
        let mut c = fight(vec![DUMMY], &order);
        put(&mut c, GhostNote, 1);
        put(&mut c, StickStrike, 2);
        put(&mut c, StickStrike, 5);
        let events = perform_with(&mut c, |s| if s == 1 { PERFECT } else { GOOD });
        assert_eq!(damage_dealt(&events), [8, 7]);
    }

    #[test]
    fn ghost_note_adds_block_and_is_lost_when_its_card_fails() {
        let mut c = fight(vec![DUMMY], &[GhostNote, GuardRoll, StickStrike]);
        put(&mut c, GhostNote, 1);
        put(&mut c, GuardRoll, 2);
        put(&mut c, StickStrike, 5);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.player().block, 6);
        let mut c = fight(vec![DUMMY], &[GhostNote, StickStrike, StickStrike]);
        put(&mut c, GhostNote, 1);
        put(&mut c, StickStrike, 2);
        put(&mut c, StickStrike, 3);
        let events = perform_with(&mut c, |s| if s == 2 { MISS } else { GOOD });
        assert_eq!(
            damage_dealt(&events),
            [4],
            "the bonus went with the failed card"
        );
        assert_eq!(c.ghost, None);
    }

    #[test]
    fn breath_counts_the_empty_slots_right_before_it() {
        // Slots 1 to 4 empty: 2 + 4 × 2, and 3 as the finisher.
        let mut c = fight(vec![DUMMY], &[Breath]);
        put(&mut c, Breath, 5);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [13]);
        // Paired: a note on slot 3 leaves one empty slot.
        let mut c = fight(vec![DUMMY], &[StickStrike, Breath]);
        put(&mut c, StickStrike, 3);
        put(&mut c, Breath, 5);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [4, 7]);
        // A placed card's rest is empty; an enemy note is not.
        let mut c = fight(vec![DUMMY], &[GuardRoll, Breath]);
        put(&mut c, GuardRoll, 2);
        put(&mut c, Breath, 5);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [9]);
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[Breath]);
        put(&mut c, Breath, 5);
        let events = perform_with(&mut c, |s| if s == 3 { PERFECT } else { GOOD });
        assert_eq!(damage_dealt(&events), [2, 7], "the counter, then 2 + 2 + 3");
    }

    #[test]
    fn cymbal_choke_sits_before_an_enemy_note_and_cancels_it() {
        let c = fight(vec![EnemySpec::skeleton(5)], &[CymbalChoke]);
        assert_eq!(c.check_place(0, 4), Ok(()));
        assert_eq!(c.check_place(0, 3), Err(PlaceError::NotBeforeEnemyNote));
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[CymbalChoke]);
        put(&mut c, CymbalChoke, 4);
        let events = perform_with(&mut c, |_| GOOD);
        assert!(events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert_eq!((c.player().hp, hp_of(&c, 0)), (30, Some(8)));
        // Perfect: the Skeleton takes its own Strike.
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[CymbalChoke]);
        put(&mut c, CymbalChoke, 4);
        perform_with(&mut c, |_| PERFECT);
        assert_eq!(hp_of(&c, 0), Some(3));
        // Even SPLAT, which cannot be parried.
        let mut c = fight(vec![EnemySpec::slime(1)], &[CymbalChoke]);
        put(&mut c, CymbalChoke, 6);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.player().hp, 30);
    }

    // basement-enemies FR-005

    fn echo_slot(c: &Combat) -> Option<u8> {
        c.notes()
            .iter()
            .find(|n| matches!(n.owner, Owner::Enemy(_, Move::Echo)))
            .map(|n| n.slot)
    }

    #[test]
    fn the_echo_follows_the_players_first_note() {
        let mut c = fight(
            vec![EnemySpec::wisp()],
            &[StickStrike, StickStrike, SnareRoll],
        );
        assert_eq!(echo_slot(&c), Some(1), "no notes yet");
        let first = put(&mut c, StickStrike, 3);
        assert_eq!(echo_slot(&c), Some(4));
        // It never blocks a placement: it moves on.
        put(&mut c, StickStrike, 4);
        assert_eq!(echo_slot(&c), Some(5));
        c.unplace(first);
        assert_eq!(echo_slot(&c), Some(5), "the first note is now on 4");
        // With every slot after the first note taken, there is no Echo.
        put(&mut c, SnareRoll, 5);
        assert_eq!(echo_slot(&c), None);
    }

    #[test]
    fn the_echo_lands_unless_parried_and_stays_put_once_performing() {
        let mut c = fight(vec![EnemySpec::wisp()], &[]);
        c.perform();
        assert_eq!(echo_slot(&c), Some(1));
        let events = perform_with(&mut c, |_| MISS);
        assert!(events.contains(&CombatEvent::EnemyStruck {
            enemy: EnemyId(0),
            by: Move::Echo
        }));
        assert_eq!(c.player().hp, 27);
        let mut c = fight(vec![EnemySpec::wisp()], &[]);
        perform_with(&mut c, |_| PERFECT);
        assert_eq!((c.player().hp, hp_of(&c, 0)), (30, Some(5)), "countered");
    }

    #[test]
    fn a_dead_wisp_takes_its_echo_with_it() {
        let mut c = fight(vec![EnemySpec::wisp()], &[KickDrum]);
        put(&mut c, KickDrum, 1);
        assert_eq!(echo_slot(&c), Some(2), "a rest holds no note");
        let events = perform_with(&mut c, |_| GOOD);
        assert!(events.contains(&CombatEvent::EnemyDied { enemy: EnemyId(0) }));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::PlayerHit { .. }))
        );
    }

    #[test]
    fn the_echo_skips_other_enemies_notes() {
        let mut c = fight(
            vec![EnemySpec::skeleton(5), EnemySpec::wisp()],
            &[StickStrike],
        );
        put(&mut c, StickStrike, 4);
        assert_eq!(echo_slot(&c), Some(6), "slot 5 holds the Strike");
    }

    #[test]
    fn cymbal_choke_cancels_only_the_note_right_after_it() {
        // The Bat's Swoop on 6 still lands; only the Strike on 5 is cancelled.
        let mut c = fight(
            vec![EnemySpec::bat(1), EnemySpec::skeleton(5)],
            &[CymbalChoke],
        );
        put(&mut c, CymbalChoke, 4);
        perform_with(&mut c, |s| if s == 4 { GOOD } else { MISS });
        assert_eq!(c.player().hp, 28);
    }

    #[test]
    fn cymbal_choke_does_nothing_once_its_note_has_moved() {
        // Kick Drum staggers the Skeleton first: its Strike moves from 5 to 7.
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[KickDrum, CymbalChoke]);
        put(&mut c, KickDrum, 1);
        put(&mut c, CymbalChoke, 4);
        let events = perform_with(&mut c, |s| if s == 7 { MISS } else { GOOD });
        assert!(!events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert_eq!(c.player().hp, 25, "the moved Strike landed");
    }

    // card-rewards FR-008..FR-017: the reward pool's new cards.

    fn grooving(enemies: Vec<EnemySpec>, order: &[Card], tier: u8) -> Combat {
        let mut c = fight(enemies, order);
        c.groove = crate::groove::Groove::at(tier);
        c
    }

    #[test]
    fn backbeat_sits_on_beat_two_or_four_and_grows_with_groove() {
        let c = fight(vec![DUMMY], &[Backbeat]);
        assert_eq!(c.check_place(0, 3), Ok(()));
        assert_eq!(c.check_place(0, 7), Ok(()));
        assert_eq!(c.check_place(0, 4), Err(PlaceError::NotOnTheBackbeat));
        assert_eq!(c.check_place(0, 5), Err(PlaceError::NotOnTheBackbeat));
        // ×1: 3. A Stick Strike after it takes the finisher.
        let mut c = fight(vec![DUMMY], &[Backbeat, StickStrike]);
        put(&mut c, Backbeat, 3);
        put(&mut c, StickStrike, 8);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [3, 7]);
        // ×3: 3 + 2 × 2, and 2 more for Groove itself; Perfect +2.
        let mut c = grooving(vec![DUMMY], &[Backbeat, StickStrike], 3);
        put(&mut c, Backbeat, 3);
        put(&mut c, StickStrike, 8);
        let events = perform_with(&mut c, |s| if s == 3 { PERFECT } else { GOOD });
        assert_eq!(damage_dealt(&events), [11, 9]);
    }

    #[test]
    fn steady_hands_blocks_more_with_groove_and_takes_the_finisher() {
        let mut c = fight(vec![DUMMY], &[SteadyHands, StickStrike]);
        put(&mut c, SteadyHands, 1);
        put(&mut c, StickStrike, 8);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.player().block, 3);
        let mut c = grooving(vec![DUMMY], &[SteadyHands], 3);
        put(&mut c, SteadyHands, 1);
        perform_with(&mut c, |_| PERFECT);
        assert_eq!(c.player().block, 3 + 4 + 2 + 3, "tiers, Perfect, finisher");
    }

    #[test]
    fn crescendo_doubles_only_in_a_clean_measure() {
        let order = [StickStrike, Crescendo, StickStrike];
        let mut c = fight(vec![DUMMY], &order);
        put(&mut c, StickStrike, 1);
        put(&mut c, Crescendo, 2);
        put(&mut c, StickStrike, 8);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [4, 10, 7]);
        // Paired: the Stick Strike before it is missed.
        let mut c = fight(vec![DUMMY], &order);
        put(&mut c, StickStrike, 1);
        put(&mut c, Crescendo, 2);
        put(&mut c, StickStrike, 8);
        let events = perform_with(&mut c, |s| if s == 1 { MISS } else { GOOD });
        assert_eq!(damage_dealt(&events), [5, 4]);
        // A missed parry counts too; Perfect adds 2.
        let mut c = fight(vec![EnemySpec::skeleton(1), DUMMY], &[Crescendo]);
        put(&mut c, Crescendo, 2);
        c.placements[0].target = Some(EnemyId(1));
        let events = perform_with(&mut c, |s| if s == 1 { MISS } else { PERFECT });
        assert_eq!(damage_dealt(&events), [5 + 2], "no finisher either");
    }

    #[test]
    fn lock_in_keeps_groove_from_falling() {
        // ×3, and the Skeleton's Strike gets through: Groove would reset.
        let mut c = grooving(vec![EnemySpec::skeleton(5)], &[LockIn], 3);
        put(&mut c, LockIn, 1);
        perform_with(&mut c, |s| if s == 5 { MISS } else { GOOD });
        c.finish_turn();
        assert_eq!(c.groove().tier(), 3);
        // Paired: without Lock In it resets.
        let mut c = grooving(vec![EnemySpec::skeleton(5)], &[LockIn], 3);
        perform_with(&mut c, |s| if s == 5 { MISS } else { GOOD });
        c.finish_turn();
        assert_eq!(c.groove().tier(), 1);
        // A clean measure still rises.
        let mut c = grooving(vec![DUMMY], &[LockIn], 2);
        put(&mut c, LockIn, 1);
        perform_with(&mut c, |_| GOOD);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 3);
        // A failed Lock In does nothing.
        let mut c = grooving(vec![DUMMY], &[LockIn], 3);
        put(&mut c, LockIn, 1);
        perform_with(&mut c, |_| MISS);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 2);
    }

    #[test]
    fn a_perfect_lock_in_raises_groove_whatever_happens() {
        let mut c = grooving(vec![EnemySpec::skeleton(5)], &[LockIn], 3);
        put(&mut c, LockIn, 1);
        perform_with(&mut c, |s| if s == 5 { MISS } else { PERFECT });
        c.finish_turn();
        assert_eq!(c.groove().tier(), 4);
        let mut c = grooving(vec![DUMMY], &[LockIn], 4);
        put(&mut c, LockIn, 1);
        perform_with(&mut c, |_| PERFECT);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 4, "capped");
        // It lasts only its own measure.
        perform_with(&mut c, |_| GOOD);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 4);
        let mut c = grooving(vec![EnemySpec::skeleton(5)], &[LockIn], 3);
        put(&mut c, LockIn, 1);
        perform_with(&mut c, |_| PERFECT);
        c.finish_turn();
        perform_with(&mut c, |_| MISS);
        c.finish_turn();
        assert_eq!(c.groove().tier(), 1);
    }

    #[test]
    fn upstroke_starts_on_a_beat_and_plays_the_off_beats() {
        let c = fight(vec![DUMMY], &[Upstroke]);
        assert_eq!(c.check_place(0, 3), Ok(()));
        assert_eq!(c.check_place(0, 2), Err(PlaceError::NotOnABeat));
        assert_eq!(c.check_place(0, 7), Err(PlaceError::OffStaff));
        // Its rests may lie over the Strike on slot 3.
        let mut c = fight(vec![EnemySpec::skeleton(3), DUMMY], &[Upstroke]);
        put(&mut c, Upstroke, 1);
        c.placements[0].target = Some(EnemyId(1));
        let slots: Vec<u8> = c.placements[0].note_slots().collect();
        assert_eq!(slots, [2, 4]);
        let events = perform_with(&mut c, |s| if s == 3 { MISS } else { PERFECT });
        assert_eq!(damage_dealt(&events), [9 + 4]);
    }

    #[test]
    fn push_sits_on_an_off_beat_and_costs_hp_when_it_fails() {
        let c = fight(vec![DUMMY], &[Push]);
        assert_eq!(c.check_place(0, 4), Ok(()));
        assert_eq!(c.check_place(0, 5), Err(PlaceError::NotOffBeat));
        let mut c = fight(vec![DUMMY], &[Push, StickStrike]);
        put(&mut c, Push, 2);
        put(&mut c, StickStrike, 8);
        let events = perform_with(&mut c, |s| if s == 2 { PERFECT } else { GOOD });
        assert_eq!(damage_dealt(&events), [13, 7]);
        assert_eq!(c.player().hp, 30);
        // Paired: missed, it costs 3 HP through block, and Groove resets.
        let mut c = grooving(vec![DUMMY], &[GuardRoll, Push], 3);
        put(&mut c, GuardRoll, 1);
        put(&mut c, Push, 4);
        let events = perform_with(&mut c, |s| if s == 4 { MISS } else { GOOD });
        assert!(events.contains(&CombatEvent::HpLost { amount: 3 }));
        assert_eq!((c.player().hp, c.player().block), (27, 4));
        c.finish_turn();
        assert_eq!(c.groove().tier(), 1);
        // It can defeat the player.
        let mut c = Combat::with_draw_order(&room(vec![DUMMY]), vec![Push], 2);
        put(&mut c, Push, 2);
        perform_with(&mut c, |_| MISS);
        assert_eq!((c.player().hp, c.outcome()), (0, Some(Outcome::Defeated)));
    }

    #[test]
    fn clave_fills_the_measure_around_the_enemy_notes() {
        let c = fight(vec![EnemySpec::bat(0), EnemySpec::skeleton(5)], &[Clave]);
        assert_eq!(c.check_place(0, 1), Ok(()), "rests over slots 3 and 5");
        assert_eq!(c.check_place(0, 2), Err(PlaceError::OffStaff));
        let c = fight(vec![EnemySpec::skeleton(4)], &[Clave]);
        assert_eq!(c.check_place(0, 1), Err(PlaceError::OnEnemyNote));
        let mut c = fight(vec![DUMMY], &[Clave]);
        put(&mut c, Clave, 1);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| GOOD)), [15 + 3]);
        let mut c = fight(vec![DUMMY], &[Clave]);
        put(&mut c, Clave, 1);
        assert_eq!(damage_dealt(&perform_with(&mut c, |_| PERFECT)), [20 + 3]);
    }

    #[test]
    fn sidestick_makes_later_parries_hit_back() {
        // Good parry after Sidestick: half the Strike, and 3 back.
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[Sidestick]);
        put(&mut c, Sidestick, 1);
        perform_with(&mut c, |_| GOOD);
        assert_eq!((c.player().hp, hp_of(&c, 0)), (28, Some(5)));
        // Paired: Sidestick after the parry does nothing for it.
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[Sidestick]);
        put(&mut c, Sidestick, 4);
        perform_with(&mut c, |_| GOOD);
        assert_eq!((c.player().hp, hp_of(&c, 0)), (28, Some(8)));
        // Perfect Sidestick and a Perfect parry: 2 + 5.
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[Sidestick]);
        put(&mut c, Sidestick, 1);
        perform_with(&mut c, |_| PERFECT);
        assert_eq!((c.player().hp, hp_of(&c, 0)), (30, Some(1)));
        assert_eq!(c.counter_bonus(), Some(5));
        // A Missed parry deals nothing back, and the bonus expires.
        let mut c = fight(vec![EnemySpec::skeleton(3)], &[Sidestick]);
        put(&mut c, Sidestick, 1);
        perform_with(&mut c, |s| if s == 3 { MISS } else { GOOD });
        assert_eq!((c.player().hp, hp_of(&c, 0)), (25, Some(8)));
        c.finish_turn();
        assert_eq!(c.counter_bonus(), None);
    }

    #[test]
    fn a_second_sidestick_replaces_the_bonus() {
        let mut c = fight(vec![DUMMY], &[Sidestick, Sidestick]);
        put(&mut c, Sidestick, 1);
        put(&mut c, Sidestick, 2);
        perform_with(&mut c, |s| if s == 1 { PERFECT } else { GOOD });
        assert_eq!(c.counter_bonus(), Some(3));
    }

    #[test]
    fn a_good_parry_that_defeats_the_player_deals_nothing_back() {
        let mut c =
            Combat::with_draw_order(&room(vec![EnemySpec::skeleton(3)]), vec![Sidestick], 2);
        put(&mut c, Sidestick, 1);
        perform_with(&mut c, |_| GOOD);
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
        assert_eq!(hp_of(&c, 0), Some(8));
    }

    #[test]
    fn cowbell_staggers_from_any_slot() {
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[Cowbell]);
        put(&mut c, Cowbell, 2);
        let events = perform_with(&mut c, |s| if s == 7 { MISS } else { GOOD });
        assert!(events.contains(&CombatEvent::EnemyStaggered { enemy: EnemyId(0) }));
        assert_eq!(damage_dealt(&events), [2 + 3]);
        assert_eq!(c.player().hp, 25, "the Strike moved to slot 7");
        // Paired: after the Strike, there is nothing left to move.
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[Cowbell]);
        put(&mut c, Cowbell, 6);
        let events = perform_with(&mut c, |s| if s == 5 { MISS } else { PERFECT });
        assert_eq!(damage_dealt(&events), [2 + 2]);
        assert_eq!(c.player().hp, 25, "the Strike landed on 5");
        // A Cowbell that kills does not stagger.
        let mut c = fight(vec![EnemySpec::bat(0)], &[Cowbell]);
        put(&mut c, Cowbell, 4);
        let events = perform_with(&mut c, |_| PERFECT);
        assert!(!events.contains(&CombatEvent::EnemyStaggered { enemy: EnemyId(0) }));
    }

    /// Performs only the notes on `slots`, in order, with `judgement`.
    fn judge_slots(c: &mut Combat, slots: &[u8], judgement: Judgement) {
        if c.phase() == Phase::Composing {
            c.perform();
        }
        for &s in slots {
            let i = c.notes().iter().position(|n| n.slot == s).unwrap();
            c.judge(i, judgement);
        }
    }

    #[test]
    fn cross_stick_blocks_for_each_enemy_note_still_to_come() {
        // The Strike on 5 and the Swoop on 6: 2 × 2. A Stick Strike on 8 is last.
        let enemies = || vec![EnemySpec::skeleton(5), EnemySpec::bat(1)];
        let mut c = fight(enemies(), &[CrossStick, StickStrike]);
        put(&mut c, CrossStick, 1);
        put(&mut c, StickStrike, 8);
        judge_slots(&mut c, &[1, 2], GOOD);
        assert_eq!(c.player().block, 4);
        // Paired: from slot 5 on, only the Swoop is still to come; Perfect: 3.
        let mut c = fight(enemies(), &[CrossStick, StickStrike]);
        put(&mut c, CrossStick, 3);
        put(&mut c, StickStrike, 8);
        judge_slots(&mut c, &[3, 4], PERFECT);
        assert_eq!(c.player().block, 6);
        let mut c = fight(vec![EnemySpec::skeleton(5)], &[CrossStick]);
        put(&mut c, CrossStick, 3);
        judge_slots(&mut c, &[3], PERFECT);
        judge_slots(&mut c, &[5], PERFECT);
        judge_slots(&mut c, &[4], PERFECT);
        assert_eq!(
            c.player().block,
            3,
            "the Strike was judged: only the finisher"
        );
    }

    // basement-enemies FR-006: the Bone Drummer's call and answer.

    fn boss(order: &[Card]) -> Combat {
        fight(vec![EnemySpec::bone_drummer()], order)
    }

    /// Perfect parries on slots 1 to 4, Good notes after.
    fn parry_perfectly(slot: u8) -> Judgement {
        if slot < 5 { PERFECT } else { GOOD }
    }

    #[test]
    fn answering_the_call_damages_the_boss() {
        // The call is on 1 and 3: answered by notes on 5 and 7 only.
        let mut c = boss(&[StickStrike, StickStrike]);
        assert_eq!(c.answer_slots(), [5, 7]);
        put(&mut c, StickStrike, 5);
        put(&mut c, StickStrike, 7);
        perform_with(&mut c, parry_perfectly);
        let hp = hp_of(&c, 0).unwrap();
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::CallAnswered { enemy: EnemyId(0) }));
        assert_eq!(hp_of(&c, 0), Some(hp - 8));
        assert_eq!(c.player().hp, 30);
        assert_eq!(c.turn(), 2);
    }

    #[test]
    fn finishing_a_turn_that_was_not_performed_does_nothing() {
        let mut c = boss(&[]);
        assert!(c.finish_turn().is_empty());
        assert_eq!((c.turn(), c.player().hp), (1, 30));
    }

    #[test]
    fn a_wrong_answer_is_a_drum_solo() {
        // Paired: the second note one slot late.
        let mut c = boss(&[StickStrike, StickStrike]);
        put(&mut c, StickStrike, 5);
        put(&mut c, StickStrike, 8);
        perform_with(&mut c, parry_perfectly);
        let hp = hp_of(&c, 0);
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::CallUnanswered { enemy: EnemyId(0) }));
        assert_eq!((c.player().hp, hp_of(&c, 0)), (24, hp));
        // An extra note on 6 spoils the answer too.
        let mut c = boss(&[StickStrike, StickStrike, StickStrike]);
        for s in [5, 6, 7] {
            put(&mut c, StickStrike, s);
        }
        perform_with(&mut c, parry_perfectly);
        c.finish_turn();
        assert_eq!(c.player().hp, 24);
        // A missed note does not answer.
        let mut c = boss(&[StickStrike, StickStrike]);
        put(&mut c, StickStrike, 5);
        put(&mut c, StickStrike, 7);
        perform_with(&mut c, |s| if s == 7 { MISS } else { parry_perfectly(s) });
        c.finish_turn();
        assert_eq!(c.player().hp, 24);
    }

    #[test]
    fn notes_before_slot_five_do_not_count_and_a_rest_answers_nothing() {
        // Guard Roll on 5 and 7: notes on 5 and 7, rests on 6 and 8.
        let mut c = boss(&[GuardRoll, GuardRoll, StickStrike]);
        put(&mut c, StickStrike, 4);
        put(&mut c, GuardRoll, 5);
        put(&mut c, GuardRoll, 7);
        perform_with(&mut c, |_| PERFECT);
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::CallAnswered { enemy: EnemyId(0) }));
    }

    #[test]
    fn block_absorbs_the_solo_before_it_expires() {
        // Guard Roll on 4 rests on 5: no answer.
        let mut c = boss(&[GuardRoll]);
        put(&mut c, GuardRoll, 4);
        perform_with(&mut c, parry_perfectly);
        c.finish_turn();
        // 4 block and the finisher's 3 take all 6.
        assert_eq!((c.player().hp, c.player().block), (30, 0));
    }

    #[test]
    fn a_solo_can_end_the_run_and_an_answer_can_clear_the_room() {
        let mut c = Combat::with_draw_order(&room(vec![EnemySpec::bone_drummer()]), vec![], 6);
        perform_with(&mut c, |_| PERFECT);
        let events = c.finish_turn();
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::TurnBegan { .. }))
        );
        // Guard Rolls answer without dealing damage; the answer finishes it.
        let mut c = boss(&[GuardRoll, GuardRoll]);
        c.enemies[0].hp = 8;
        put(&mut c, GuardRoll, 5);
        put(&mut c, GuardRoll, 7);
        perform_with(&mut c, |_| GOOD);
        let events = c.finish_turn();
        assert!(matches!(c.outcome(), Some(Outcome::Cleared { .. })));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::TurnBegan { .. }))
        );
    }

    #[test]
    fn the_answer_slots_stay_put_when_the_call_is_staggered() {
        // Turn 3's call is on 2 and 4. A downbeat Kick staggers the boss: the
        // Call on 4 moves onto the player's note on 6 and is removed, and the
        // one on 2 moves to 4. The answer is still 6 and 8.
        let mut c = boss(&[KickDrum, StickStrike, StickStrike]);
        for _ in 0..2 {
            perform_with(&mut c, parry_perfectly);
            c.finish_turn();
        }
        assert_eq!(c.answer_slots(), [6, 8]);
        put(&mut c, KickDrum, 1);
        put(&mut c, StickStrike, 6);
        put(&mut c, StickStrike, 8);
        let events = perform_with(&mut c, |_| GOOD);
        assert!(events.contains(&CombatEvent::NoteRemoved { enemy: EnemyId(0) }));
        assert_eq!(c.answer_slots(), [6, 8]);
        let events = c.finish_turn();
        assert!(events.contains(&CombatEvent::CallAnswered { enemy: EnemyId(0) }));
    }
}
