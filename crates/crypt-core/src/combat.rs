//! Beat-stepped card combat (combat, pure-beat-stepped-combat-core).

use std::collections::VecDeque;

use crate::card::{self, Card};
use crate::content::{BEATS_PER_MEASURE, Room};
use crate::enemy::{Enemy, EnemyId, EnemyKind, Intent, Telegraph};
use crate::groove::Groove;
use crate::rng::SplitMix64;

pub const HAND_SLOTS: usize = 4;

/// A graded input (beat-and-timing FR-006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Perfect,
    Good,
}

/// What the player did on a beat (combat FR-007, FR-014).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A slot key, 0-based.
    Slot(usize),
    Space,
    /// Releasing the held key of a charge.
    Release,
}

/// One beat's input, as judged by the timing layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeatInput {
    Miss,
    /// The middle beat of a charge, with its key still held (combat FR-014).
    Hold,
    Act {
        action: Action,
        grade: Grade,
    },
}

/// A direction along the row, for targeting (combat FR-005).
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

/// Everything that happened on a beat, in order, for presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CombatEvent {
    Rested,
    CardPlayed {
        card: Card,
    },
    ChargeStarted,
    ChargeLost,
    BlockGained {
        amount: u32,
    },
    EvadeGained,
    /// Block and evade expiring at the end of a measure.
    DefenceExpired,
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
    EnemyDied {
        enemy: EnemyId,
    },
    /// An enemy took a step of its pattern.
    EnemyActed {
        enemy: EnemyId,
        intent: Intent,
    },
    PlayerHit {
        by: EnemyId,
        amount: u32,
        absorbed: u32,
        evaded: bool,
    },
    Drew {
        slot: usize,
        card: Card,
    },
    Reshuffled,
    GrooveSettled {
        tier: u8,
        streak: u8,
    },
    RoomCleared {
        gold: u32,
    },
    PlayerDefeated,
}

/// A charge in progress (combat FR-014).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charge {
    pub slot: usize,
    /// The beat it began on, *c*.
    pub start: u32,
}

/// The position of a room beat within its measure, 1 to 4 (beat-and-timing FR-002).
pub const fn beat_in_measure(beat: u32) -> u32 {
    (beat - 1) % BEATS_PER_MEASURE + 1
}

/// One room's fight.
#[derive(Clone, Debug)]
pub struct Combat {
    player: Player,
    /// Living enemies, left to right (combat FR-001).
    enemies: Vec<Enemy>,
    target: Option<EnemyId>,
    hand: [Option<Card>; HAND_SLOTS],
    /// Top of the pile first.
    draw: VecDeque<Card>,
    discard: Vec<Card>,
    rng: SplitMix64,
    groove: Groove,
    /// The last beat resolved; 0 before beat 1.
    beat: u32,
    charge: Option<Charge>,
    /// Drum Fill's bonus (drummer-starter-deck FR-004). It is cleared at the
    /// end of every measure, so a bonus held is always this measure's.
    fill: Option<u32>,
    /// Whether the next beat is a reshuffle beat (combat FR-008).
    reshuffle_next: bool,
    base_gold: u32,
    outcome: Option<Outcome>,
}

/// What one beat has produced so far.
#[derive(Default)]
struct BeatLog {
    events: Vec<CombatEvent>,
    lost_hp: bool,
}

impl Combat {
    /// A fight with the deck shuffled from `seed` (combat FR-004).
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
        let enemies: Vec<Enemy> = room
            .enemies
            .iter()
            .enumerate()
            .map(|(i, &spec)| Enemy::new(EnemyId(i), spec))
            .collect();
        let mut combat = Combat {
            player: Player {
                hp,
                block: 0,
                evade: false,
            },
            target: enemies.first().map(|e| e.id),
            enemies,
            hand: [None; HAND_SLOTS],
            draw: draw.into(),
            discard: Vec::new(),
            rng,
            groove: Groove::default(),
            beat: 0,
            charge: None,
            fill: None,
            reshuffle_next: false,
            base_gold: room.base_gold,
            outcome: None,
        };
        combat.refill(&mut Vec::new());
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

    pub fn target(&self) -> Option<EnemyId> {
        self.target
    }

    pub fn hand(&self) -> &[Option<Card>; HAND_SLOTS] {
        &self.hand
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

    /// The last beat resolved, 0 before the first.
    pub fn beat(&self) -> u32 {
        self.beat
    }

    pub fn charge(&self) -> Option<Charge> {
        self.charge
    }

    pub fn fill_bonus(&self) -> Option<u32> {
        self.fill
    }

    /// Whether the next beat is a reshuffle beat (combat FR-008).
    pub fn reshuffle_next(&self) -> bool {
        self.reshuffle_next
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// What each enemy will do, left to right (combat FR-015).
    pub fn telegraphs(&self) -> Vec<Telegraph> {
        self.enemies
            .iter()
            .map(|e| e.telegraph(self.beat + 1))
            .collect()
    }

    /// Moves the target along the row (combat FR-005).
    pub fn retarget(&mut self, side: Side) {
        if self.outcome.is_some() {
            return;
        }
        let Some(i) = self.target_index() else {
            return;
        };
        let next = match side {
            Side::Left => i.checked_sub(1),
            Side::Right => Some(i + 1),
        };
        if let Some(e) = next.and_then(|n| self.enemies.get(n)) {
            self.target = Some(e.id);
        }
    }

    fn target_index(&self) -> Option<usize> {
        let target = self.target?;
        self.enemies.iter().position(|e| e.id == target)
    }

    /// Loses the charge in progress, if any, between beats (combat FR-014).
    pub fn abandon_charge(&mut self) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        self.lose_charge(&mut events);
        events
    }

    /// Resolves the next beat (combat FR-006).
    pub fn resolve_beat(&mut self, input: BeatInput) -> Vec<CombatEvent> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        self.beat += 1;
        let mut log = BeatLog::default();
        let reshuffle_now = std::mem::take(&mut self.reshuffle_next);

        // 1. The player's action.
        self.player_action(input, reshuffle_now, &mut log);
        if self.outcome.is_some() {
            return log.events;
        }

        // 2. Refill, after the reshuffle on a reshuffle beat (combat FR-008).
        if reshuffle_now {
            self.reshuffle(&mut log.events);
        }
        self.refill(&mut log.events);

        // 3. Each living enemy, left to right.
        let ids: Vec<EnemyId> = self.enemies.iter().map(|e| e.id).collect();
        for id in ids {
            self.enemy_action(id, &mut log);
            if self.outcome.is_some() {
                return log.events;
            }
        }

        // 4. Block, evade (combat FR-011) and the fill bonus
        //    (drummer-starter-deck FR-004) expire at the end of the measure.
        if beat_in_measure(self.beat) == BEATS_PER_MEASURE {
            if self.player.block > 0 || self.player.evade {
                self.player.block = 0;
                self.player.evade = false;
                log.events.push(CombatEvent::DefenceExpired);
            }
            self.fill = None;
        }

        // 5. Groove (combat FR-012).
        let clean = matches!(input, BeatInput::Act { .. } | BeatInput::Hold);
        self.groove.settle(clean, log.lost_hp);
        log.events.push(CombatEvent::GrooveSettled {
            tier: self.groove.tier(),
            streak: self.groove.streak(),
        });
        log.events
    }

    // Player actions (combat FR-007).

    fn player_action(&mut self, input: BeatInput, reshuffle_now: bool, log: &mut BeatLog) {
        let (action, grade) = match input {
            BeatInput::Miss => {
                self.lose_charge(&mut log.events);
                return;
            }
            BeatInput::Hold => {
                debug_assert!(
                    self.charge.is_some_and(|c| c.start + 1 == self.beat),
                    "Hold outside a charge's middle beat"
                );
                return;
            }
            BeatInput::Act { action, grade } => (action, grade),
        };
        let perfect = grade == Grade::Perfect;

        if let Some(charge) = self.charge {
            if action == Action::Release && self.beat == charge.start + 2 {
                self.release_charge(charge, perfect, log);
            } else {
                self.lose_charge(&mut log.events);
            }
            return;
        }

        let card = match action {
            Action::Slot(slot) if !reshuffle_now => self
                .hand
                .get(slot)
                .copied()
                .flatten()
                .map(|card| (slot, card)),
            _ => None,
        };
        let Some((slot, card)) = card else {
            log.events.push(CombatEvent::Rested);
            return;
        };
        match card {
            Card::StickStrike | Card::KickDrum => self.play_attack(slot, card, perfect, log),
            Card::GuardRoll => {
                self.spend(slot, &mut log.events);
                let amount = card::GUARD_BLOCK + if perfect { card::GUARD_PERFECT } else { 0 };
                self.player.block += amount;
                log.events.push(CombatEvent::BlockGained { amount });
            }
            Card::DrumFill => {
                self.spend(slot, &mut log.events);
                self.player.evade = true;
                log.events.push(CombatEvent::EvadeGained);
                self.fill = Some(if perfect {
                    card::FILL_BONUS_PERFECT
                } else {
                    card::FILL_BONUS
                });
            }
            Card::SnareRoll => {
                self.charge = Some(Charge {
                    slot,
                    start: self.beat,
                });
                log.events.push(CombatEvent::ChargeStarted);
            }
        }
    }

    /// Plays Stick Strike or Kick Drum at the target (drummer-starter-deck
    /// FR-001, FR-002; basement-enemies FR-001).
    fn play_attack(&mut self, slot: usize, card: Card, perfect: bool, log: &mut BeatLog) {
        self.spend(slot, &mut log.events);
        let fill = self.take_fill_bonus();
        let Some(target) = self.target else {
            return;
        };
        if self.enemy(target).is_some_and(|e| e.airborne) {
            log.events.push(CombatEvent::AttackMissed { enemy: target });
            return;
        }
        let downbeat = beat_in_measure(self.beat) == 1;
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
        let amount = base + if perfect { bonus } else { 0 } + fill;
        let survived = self.damage_enemy(target, amount, log);
        if card == Card::KickDrum && downbeat && survived {
            self.enemy_mut(target).staggered = true;
            log.events
                .push(CombatEvent::EnemyStaggered { enemy: target });
        }
    }

    /// Snare Roll's release (combat FR-014, drummer-starter-deck FR-003).
    fn release_charge(&mut self, charge: Charge, perfect: bool, log: &mut BeatLog) {
        self.charge = None;
        self.spend(charge.slot, &mut log.events);
        let amount = card::SNARE_DAMAGE
            + if perfect { card::SNARE_PERFECT } else { 0 }
            + self.take_fill_bonus();
        let ids: Vec<EnemyId> = self.enemies.iter().map(|e| e.id).collect();
        for id in ids {
            self.damage_enemy(id, amount, log);
            if self.outcome.is_some() {
                return;
            }
        }
    }

    fn lose_charge(&mut self, events: &mut Vec<CombatEvent>) {
        if let Some(charge) = self.charge.take() {
            if let Some(card) = self.hand[charge.slot].take() {
                self.discard.push(card);
            }
            events.push(CombatEvent::ChargeLost);
        }
    }

    /// Moves a slot's card to the discard pile (combat FR-008).
    fn spend(&mut self, slot: usize, events: &mut Vec<CombatEvent>) {
        if let Some(card) = self.hand[slot].take() {
            self.discard.push(card);
            events.push(CombatEvent::CardPlayed { card });
        }
    }

    fn take_fill_bonus(&mut self) -> u32 {
        self.fill.take().unwrap_or(0)
    }

    // Hand (combat FR-008).

    fn refill(&mut self, events: &mut Vec<CombatEvent>) {
        for slot in 0..HAND_SLOTS {
            if self.hand[slot].is_some() {
                continue;
            }
            match self.draw.pop_front() {
                Some(card) => {
                    self.hand[slot] = Some(card);
                    events.push(CombatEvent::Drew { slot, card });
                }
                None => self.reshuffle_next = true,
            }
        }
    }

    fn reshuffle(&mut self, events: &mut Vec<CombatEvent>) {
        let mut cards = std::mem::take(&mut self.discard);
        self.rng.shuffle(&mut cards);
        self.draw.extend(cards);
        events.push(CombatEvent::Reshuffled);
    }

    // Enemies (basement-enemies).

    fn enemy_action(&mut self, id: EnemyId, log: &mut BeatLog) {
        let beat = self.beat;
        let Some(intent) = self.enemy_mut(id).act(beat) else {
            return;
        };
        log.events
            .push(CombatEvent::EnemyActed { enemy: id, intent });
        if let Some(amount) = intent.damage() {
            self.damage_player(id, amount, log);
        }
    }

    // Damage (combat FR-009).

    fn damage_player(&mut self, by: EnemyId, amount: u32, log: &mut BeatLog) {
        if std::mem::take(&mut self.player.evade) {
            log.events.push(CombatEvent::PlayerHit {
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
            log.lost_hp = true;
        }
        self.player.hp = self.player.hp.saturating_sub(rest);
        log.events.push(CombatEvent::PlayerHit {
            by,
            amount,
            absorbed,
            evaded: false,
        });
        if self.player.hp == 0 {
            self.outcome = Some(Outcome::Defeated);
            log.events.push(CombatEvent::PlayerDefeated);
        }
    }

    /// Returns whether the enemy survived.
    fn damage_enemy(&mut self, id: EnemyId, amount: u32, log: &mut BeatLog) -> bool {
        let enemy = self.enemy_mut(id);
        enemy.hp = enemy.hp.saturating_sub(amount);
        let dead = enemy.hp == 0;
        log.events
            .push(CombatEvent::EnemyDamaged { enemy: id, amount });
        if !dead {
            return true;
        }
        let index = self
            .enemies
            .iter()
            .position(|e| e.id == id)
            .expect("a damaged enemy is alive");
        self.enemies.remove(index);
        log.events.push(CombatEvent::EnemyDied { enemy: id });
        // combat FR-005: the nearest living enemy to the right, else the left.
        if self.target == Some(id) {
            self.target = self
                .enemies
                .get(index)
                .or_else(|| self.enemies.last())
                .map(|e| e.id);
        }
        if self.enemies.is_empty() {
            let gold = self.base_gold * u32::from(self.groove.tier());
            self.outcome = Some(Outcome::Cleared { gold });
            log.events.push(CombatEvent::RoomCleared { gold });
        }
        false
    }

    fn enemy_mut(&mut self, id: EnemyId) -> &mut Enemy {
        self.enemies
            .iter_mut()
            .find(|e| e.id == id)
            .expect("enemy ids refer to living enemies")
    }

    /// Whether `kind` is in the row; for presentation and tests.
    pub fn has(&self, kind: EnemyKind) -> bool {
        self.enemies.iter().any(|e| e.kind == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card::*;
    use crate::enemy::EnemySpec;

    fn spec(kind: EnemyKind, phase: usize) -> EnemySpec {
        EnemySpec { kind, phase }
    }

    const DUMMY: EnemySpec = EnemySpec {
        kind: EnemyKind::Dummy,
        phase: 0,
    };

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

    fn good(action: Action) -> BeatInput {
        BeatInput::Act {
            action,
            grade: Grade::Good,
        }
    }

    fn perfect(action: Action) -> BeatInput {
        BeatInput::Act {
            action,
            grade: Grade::Perfect,
        }
    }

    const REST: BeatInput = BeatInput::Act {
        action: Action::Space,
        grade: Grade::Good,
    };

    fn slot(n: usize) -> Action {
        Action::Slot(n)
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

    /// Rests until `beat` has resolved.
    fn rest_until(c: &mut Combat, beat: u32) {
        while c.beat() < beat {
            c.resolve_beat(REST);
        }
    }

    // combat FR-001, FR-004

    #[test]
    fn a_room_starts_with_its_row_and_an_opening_hand() {
        let c = fight(
            vec![spec(EnemyKind::Bat, 0), spec(EnemyKind::Skeleton, 0)],
            &[StickStrike, GuardRoll, KickDrum, SnareRoll, DrumFill],
        );
        let kinds: Vec<_> = c.enemies().iter().map(|e| e.kind).collect();
        assert_eq!(kinds, [EnemyKind::Bat, EnemyKind::Skeleton]);
        assert_eq!(
            c.hand(),
            &[
                Some(StickStrike),
                Some(GuardRoll),
                Some(KickDrum),
                Some(SnareRoll)
            ]
        );
        assert_eq!(c.draw_pile(), 1);
        assert_eq!(c.discard_pile(), 0);
        assert_eq!(c.player().hp, 30);
        assert!(c.has(EnemyKind::Bat) && !c.has(EnemyKind::GreenSlime));
    }

    #[test]
    fn a_shuffled_deck_depends_on_the_seed() {
        let deck = card::starter_deck();
        let a = Combat::new(&room(vec![DUMMY]), deck.clone(), 30, 1);
        let b = Combat::new(&room(vec![DUMMY]), deck.clone(), 30, 1);
        assert_eq!(a.hand(), b.hand());
        let differs = (2..20)
            .any(|seed| Combat::new(&room(vec![DUMMY]), deck.clone(), 30, seed).hand() != a.hand());
        assert!(differs);
    }

    // combat FR-005

    #[test]
    fn the_target_starts_leftmost_and_moves_without_wrapping() {
        let mut c = fight(vec![DUMMY, DUMMY, DUMMY], &[GuardRoll; 4]);
        assert_eq!(c.target(), Some(EnemyId(0)));
        c.retarget(Side::Left);
        assert_eq!(c.target(), Some(EnemyId(0)));
        c.retarget(Side::Right);
        c.retarget(Side::Right);
        assert_eq!(c.target(), Some(EnemyId(2)));
        c.retarget(Side::Right);
        assert_eq!(c.target(), Some(EnemyId(2)));
        c.retarget(Side::Left);
        assert_eq!(c.target(), Some(EnemyId(1)));
    }

    #[test]
    fn a_dead_target_passes_to_the_right_then_the_left() {
        let weak = spec(EnemyKind::Bat, 3); // perches first: on the ground after beat 1
        let mut c = fight(vec![DUMMY, weak, DUMMY], &[StickStrike; 8]);
        c.retarget(Side::Right);
        c.resolve_beat(REST);
        c.resolve_beat(perfect(slot(0))); // 6 damage: the Bat dies
        assert_eq!(c.enemies().len(), 2);
        assert_eq!(c.target(), Some(EnemyId(2)), "to its right");

        let mut c = fight(vec![DUMMY, weak], &[StickStrike; 8]);
        c.retarget(Side::Right);
        c.resolve_beat(REST);
        c.resolve_beat(perfect(slot(0)));
        assert_eq!(
            c.target(),
            Some(EnemyId(0)),
            "nothing to its right: the left"
        );
    }

    #[test]
    fn a_dead_enemy_that_is_not_the_target_leaves_the_target_alone() {
        let weak = spec(EnemyKind::Bat, 3);
        let mut c = fight(
            vec![weak, DUMMY],
            &[SnareRoll, StickStrike, StickStrike, StickStrike],
        );
        c.retarget(Side::Right);
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(BeatInput::Hold);
        c.resolve_beat(good(Action::Release)); // 5 to both: the Bat dies
        assert_eq!(c.enemies().len(), 1);
        assert_eq!(c.target(), Some(EnemyId(1)));
    }

    // combat FR-006

    #[test]
    fn the_player_acts_before_enemies() {
        // The Skeleton strikes on beat 1, but a downbeat Perfect Kick Drum kills it first.
        let mut c = fight(vec![spec(EnemyKind::Skeleton, 3), DUMMY], &[KickDrum; 4]);
        let events = c.resolve_beat(perfect(slot(0)));
        assert_eq!(c.player().hp, 30);
        assert!(events.contains(&CombatEvent::EnemyDied { enemy: EnemyId(0) }));
        // Paired: resting lets it strike.
        let mut c = fight(vec![spec(EnemyKind::Skeleton, 3), DUMMY], &[KickDrum; 4]);
        c.resolve_beat(REST);
        assert_eq!(c.player().hp, 25);
    }

    #[test]
    fn enemies_act_left_to_right() {
        let mut c = fight(
            vec![spec(EnemyKind::Skeleton, 3), spec(EnemyKind::Bat, 2)],
            &[GuardRoll; 4],
        );
        let events = c.resolve_beat(REST);
        let hits: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                CombatEvent::PlayerHit { by, .. } => Some(*by),
                _ => None,
            })
            .collect();
        assert_eq!(hits, [EnemyId(0), EnemyId(1)]);
    }

    #[test]
    fn clearing_the_room_stops_the_beat() {
        let weak = spec(EnemyKind::Bat, 3);
        let mut c = fight(
            vec![weak],
            &[StickStrike, StickStrike, StickStrike, StickStrike],
        );
        c.resolve_beat(REST);
        let events = c.resolve_beat(perfect(slot(0)));
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 10 }));
        assert_eq!(events.last(), Some(&CombatEvent::RoomCleared { gold: 10 }));
        assert!(!events.iter().any(|e| matches!(e, CombatEvent::Drew { .. })));
        assert!(
            c.resolve_beat(REST).is_empty(),
            "no beats after the outcome"
        );
    }

    #[test]
    fn defeat_ends_the_fight_at_once() {
        let mut c = Combat::with_draw_order(
            &room(vec![spec(EnemyKind::Skeleton, 3), spec(EnemyKind::Bat, 2)]),
            vec![GuardRoll; 4],
            5,
        );
        let events = c.resolve_beat(REST);
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
        assert_eq!(events.last(), Some(&CombatEvent::PlayerDefeated));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::PlayerHit { by: EnemyId(1), .. })),
            "the Bat never acts"
        );
    }

    // combat FR-007

    #[test]
    fn a_slot_key_plays_its_card_and_space_rests() {
        let mut c = fight(
            vec![DUMMY],
            &[GuardRoll, StickStrike, GuardRoll, GuardRoll, GuardRoll],
        );
        let events = c.resolve_beat(good(slot(1)));
        assert_eq!(damage_dealt(&events), [4]);
        assert_eq!(c.hand()[1], Some(GuardRoll), "refilled from the pile");
        assert_eq!((c.draw_pile(), c.discard_pile()), (0, 1));
        let events = c.resolve_beat(REST);
        assert!(events.contains(&CombatEvent::Rested));
        assert_eq!(hp_of(&c, 0), Some(95));
    }

    #[test]
    fn an_empty_slot_is_a_rest() {
        let mut c = fight(vec![DUMMY], &[StickStrike, StickStrike]);
        let events = c.resolve_beat(good(slot(3)));
        assert!(events.contains(&CombatEvent::Rested));
        assert_eq!(c.groove().streak(), 1, "a valid, clean action");
    }

    // combat FR-008

    #[test]
    fn running_out_makes_the_next_beat_a_reshuffle_beat() {
        let mut c = fight(
            vec![DUMMY],
            &[StickStrike, StickStrike, StickStrike, StickStrike],
        );
        assert!(!c.reshuffle_next());
        c.resolve_beat(good(slot(0)));
        assert!(c.reshuffle_next());
        assert_eq!(c.hand()[0], None);
        // On the reshuffle beat a slot key is a Rest.
        let events = c.resolve_beat(good(slot(1)));
        assert!(events.contains(&CombatEvent::Rested));
        assert!(events.contains(&CombatEvent::Reshuffled));
        assert_eq!(c.hand()[0], Some(StickStrike));
        assert_eq!(c.hand()[1], Some(StickStrike), "slot 2 was not played");
        assert!(!c.reshuffle_next());
        assert_eq!(c.discard_pile(), 0);
    }

    #[test]
    fn a_reshuffle_beat_with_no_input_is_a_miss_but_still_reshuffles() {
        let mut c = fight(vec![DUMMY], &[StickStrike; 4]);
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(good(slot(1))); // reshuffle beat
        // Paired with the beat above: the same pile, now missed.
        let mut d = fight(vec![DUMMY], &[StickStrike; 4]);
        d.resolve_beat(good(slot(0)));
        let events = d.resolve_beat(BeatInput::Miss);
        assert!(events.contains(&CombatEvent::Reshuffled));
        assert_eq!(c.groove().streak(), 2);
        assert_eq!(d.groove().streak(), 0);
    }

    // combat FR-009, FR-011

    #[test]
    fn block_absorbs_damage_before_hp() {
        let mut c = fight(vec![spec(EnemyKind::Skeleton, 2)], &[GuardRoll; 4]);
        c.resolve_beat(good(slot(0))); // 4 block; the Skeleton raises
        let events = c.resolve_beat(REST); // strikes for 5
        assert!(events.contains(&CombatEvent::PlayerHit {
            by: EnemyId(0),
            amount: 5,
            absorbed: 4,
            evaded: false
        }));
        assert_eq!(c.player().hp, 29);
        assert_eq!(c.player().block, 0);
        assert_eq!(c.groove().tier(), 1);
    }

    #[test]
    fn evade_prevents_a_whole_hit_before_block() {
        let mut c = fight(
            vec![spec(EnemyKind::Skeleton, 1)],
            &[
                GuardRoll, DrumFill, GuardRoll, GuardRoll, GuardRoll, GuardRoll,
            ],
        );
        c.resolve_beat(good(slot(0))); // 4 block
        c.resolve_beat(good(slot(1))); // evade
        let events = c.resolve_beat(REST); // strike for 5
        assert!(events.contains(&CombatEvent::PlayerHit {
            by: EnemyId(0),
            amount: 5,
            absorbed: 5,
            evaded: true
        }));
        assert_eq!(c.player().hp, 30);
        assert_eq!(c.player().block, 4, "block untouched");
        assert!(!c.player().evade, "used up");
    }

    #[test]
    fn evade_does_not_stack() {
        // The Skeleton strikes and the Bat swoops on beat 3.
        let mut c = fight(
            vec![DUMMY, spec(EnemyKind::Skeleton, 1), spec(EnemyKind::Bat, 0)],
            &[
                DrumFill, DrumFill, GuardRoll, GuardRoll, GuardRoll, GuardRoll,
            ],
        );
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(good(slot(1)));
        assert!(c.player().evade);
        let events = c.resolve_beat(REST);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, CombatEvent::PlayerHit { evaded: true, .. }))
        );
        assert_eq!(c.player().hp, 28, "the second hit lands");
    }

    #[test]
    fn block_evade_and_fill_expire_on_the_fourth_beat() {
        let mut c = fight(
            vec![DUMMY],
            &[GuardRoll, DrumFill, StickStrike, GuardRoll, GuardRoll],
        );
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(good(slot(1)));
        rest_until(&mut c, 3);
        assert_eq!(c.player().block, 4);
        assert!(c.player().evade);
        assert_eq!(c.fill_bonus(), Some(3));
        let events = c.resolve_beat(REST);
        assert!(events.contains(&CombatEvent::DefenceExpired));
        assert_eq!(c.player().block, 0);
        assert!(!c.player().evade);
        assert_eq!(c.fill_bonus(), None);
        // Nothing to expire: no event.
        rest_until(&mut c, 7);
        assert!(!c.resolve_beat(REST).contains(&CombatEvent::DefenceExpired));
    }

    #[test]
    fn evade_alone_expires_too() {
        let mut c = fight(vec![DUMMY], &[DrumFill, GuardRoll, GuardRoll, GuardRoll]);
        rest_until(&mut c, 3);
        c.resolve_beat(good(slot(0)));
        assert!(!c.player().evade);
    }

    #[test]
    fn block_adds_up() {
        let mut c = fight(vec![DUMMY], &[GuardRoll; 6]);
        c.resolve_beat(perfect(slot(0)));
        c.resolve_beat(good(slot(1)));
        assert_eq!(c.player().block, 10);
    }

    // combat FR-010, drummer-starter-deck FR-001

    #[test]
    fn stick_strike_deals_four_or_six_on_a_perfect() {
        let mut c = fight(vec![DUMMY], &[StickStrike; 6]);
        assert_eq!(damage_dealt(&c.resolve_beat(good(slot(0)))), [4]);
        assert_eq!(damage_dealt(&c.resolve_beat(perfect(slot(1)))), [6]);
    }

    #[test]
    fn guard_roll_blocks_four_or_six_on_a_perfect() {
        let mut c = fight(vec![DUMMY], &[GuardRoll; 6]);
        let events = c.resolve_beat(good(slot(0)));
        assert!(events.contains(&CombatEvent::BlockGained { amount: 4 }));
        let events = c.resolve_beat(perfect(slot(1)));
        assert!(events.contains(&CombatEvent::BlockGained { amount: 6 }));
    }

    // drummer-starter-deck FR-002

    #[test]
    fn kick_drum_on_a_downbeat_deals_seven_and_staggers() {
        let mut c = fight(
            vec![spec(EnemyKind::Skeleton, 3)],
            &[KickDrum, GuardRoll, GuardRoll, GuardRoll],
        );
        let events = c.resolve_beat(good(slot(0)));
        assert_eq!(damage_dealt(&events), [7]);
        assert!(events.contains(&CombatEvent::EnemyStaggered { enemy: EnemyId(0) }));
        assert_eq!(c.player().hp, 30, "the beat 1 Strike was skipped");
        c.resolve_beat(REST);
        assert_eq!(c.player().hp, 25, "and lands on beat 2");
    }

    #[test]
    fn kick_drum_off_the_downbeat_deals_three_and_does_not_stagger() {
        let mut c = fight(vec![DUMMY], &[GuardRoll, KickDrum, GuardRoll, GuardRoll]);
        c.resolve_beat(REST);
        let events = c.resolve_beat(perfect(slot(1)));
        assert_eq!(damage_dealt(&events), [5]);
        assert!(!c.enemy(EnemyId(0)).unwrap().staggered);
    }

    #[test]
    fn a_kick_that_kills_does_not_stagger() {
        let mut c = fight(vec![spec(EnemyKind::Skeleton, 0), DUMMY], &[KickDrum; 4]);
        let events = c.resolve_beat(perfect(slot(0)));
        assert_eq!(damage_dealt(&events), [9]);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::EnemyStaggered { .. }))
        );
    }

    // basement-enemies FR-001

    #[test]
    fn attacks_miss_an_airborne_bat_and_use_up_the_card() {
        let mut c = fight(
            vec![spec(EnemyKind::Bat, 0)],
            &[
                StickStrike,
                StickStrike,
                StickStrike,
                StickStrike,
                GuardRoll,
            ],
        );
        let events = c.resolve_beat(perfect(slot(0)));
        assert!(events.contains(&CombatEvent::AttackMissed { enemy: EnemyId(0) }));
        assert_eq!(hp_of(&c, 0), Some(4));
        assert_eq!(c.hand()[0], Some(GuardRoll), "the card was played");
    }

    #[test]
    fn the_bat_can_be_hit_on_the_beats_after_a_swoop_and_a_perch() {
        // Fly, Fly, Swoop on beat 3: hittable on beats 4 and 5.
        for (beat, hittable) in [(3, false), (4, true), (5, true), (6, false)] {
            let mut c = fight(
                vec![spec(EnemyKind::Bat, 0), DUMMY],
                &[GuardRoll, GuardRoll, GuardRoll, StickStrike, StickStrike],
            );
            rest_until(&mut c, beat - 1);
            let events = c.resolve_beat(good(slot(3)));
            assert_eq!(!damage_dealt(&events).is_empty(), hittable, "beat {beat}");
        }
    }

    #[test]
    fn a_missed_attack_still_uses_up_the_fill_bonus() {
        let mut c = fight(
            vec![spec(EnemyKind::Bat, 0)],
            &[DrumFill, StickStrike, GuardRoll, GuardRoll, GuardRoll],
        );
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(good(slot(1)));
        assert_eq!(c.fill_bonus(), None);
    }

    // drummer-starter-deck FR-004

    #[test]
    fn drum_fill_adds_three_or_five_to_the_next_attack_only() {
        let mut c = fight(
            vec![DUMMY],
            &[
                DrumFill,
                StickStrike,
                StickStrike,
                GuardRoll,
                GuardRoll,
                GuardRoll,
            ],
        );
        c.resolve_beat(good(slot(0)));
        assert_eq!(damage_dealt(&c.resolve_beat(good(slot(1)))), [7]);
        assert_eq!(damage_dealt(&c.resolve_beat(good(slot(2)))), [4]);
        let mut c = fight(
            vec![DUMMY],
            &[DrumFill, StickStrike, GuardRoll, GuardRoll, GuardRoll],
        );
        c.resolve_beat(perfect(slot(0)));
        assert_eq!(damage_dealt(&c.resolve_beat(good(slot(1)))), [9]);
    }

    #[test]
    fn a_second_drum_fill_replaces_the_bonus() {
        let mut c = fight(
            vec![DUMMY],
            &[DrumFill, DrumFill, StickStrike, GuardRoll, GuardRoll],
        );
        c.resolve_beat(perfect(slot(0)));
        c.resolve_beat(good(slot(1)));
        assert_eq!(c.fill_bonus(), Some(3));
    }

    #[test]
    fn the_fill_bonus_expires_at_the_end_of_the_measure() {
        let mut c = fight(
            vec![DUMMY],
            &[GuardRoll, GuardRoll, GuardRoll, DrumFill, StickStrike],
        );
        rest_until(&mut c, 3);
        c.resolve_beat(good(slot(3))); // beat 4
        assert_eq!(damage_dealt(&c.resolve_beat(good(slot(3)))), [4]);
    }

    // combat FR-014, drummer-starter-deck FR-003

    #[test]
    fn snare_roll_hits_every_enemy_including_airborne_ones() {
        let mut c = fight(
            vec![spec(EnemyKind::Bat, 0), DUMMY, DUMMY],
            &[SnareRoll, GuardRoll, GuardRoll, GuardRoll, GuardRoll],
        );
        let events = c.resolve_beat(good(slot(0)));
        assert!(events.contains(&CombatEvent::ChargeStarted));
        assert_eq!(c.charge(), Some(Charge { slot: 0, start: 1 }));
        c.resolve_beat(BeatInput::Hold);
        let events = c.resolve_beat(perfect(Action::Release));
        assert_eq!(damage_dealt(&events), [7, 7, 7]);
        assert!(c.charge().is_none());
        assert_eq!(c.hand()[0], Some(GuardRoll));
    }

    #[test]
    fn the_fill_bonus_applies_to_every_snare_hit() {
        let mut c = fight(
            vec![DUMMY, DUMMY],
            &[DrumFill, SnareRoll, GuardRoll, GuardRoll, GuardRoll],
        );
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(good(slot(1)));
        c.resolve_beat(BeatInput::Hold);
        let events = c.resolve_beat(good(Action::Release));
        assert_eq!(damage_dealt(&events), [8, 8]);
    }

    #[test]
    fn a_charge_is_lost_by_releasing_early_or_missing() {
        for input in [BeatInput::Miss, good(Action::Space), good(slot(1))] {
            let mut c = fight(
                vec![DUMMY],
                &[SnareRoll, GuardRoll, GuardRoll, GuardRoll, StickStrike],
            );
            c.resolve_beat(good(slot(0)));
            c.resolve_beat(BeatInput::Hold);
            let events = c.resolve_beat(input);
            assert!(events.contains(&CombatEvent::ChargeLost), "{input:?}");
            assert!(damage_dealt(&events).is_empty());
            assert_eq!(c.hand()[0], Some(StickStrike), "discarded and refilled");
        }
    }

    #[test]
    fn a_release_on_the_middle_beat_loses_the_charge() {
        let mut c = fight(vec![DUMMY], &[SnareRoll, GuardRoll, GuardRoll, GuardRoll]);
        c.resolve_beat(good(slot(0)));
        let events = c.resolve_beat(good(Action::Release));
        assert!(events.contains(&CombatEvent::ChargeLost));
    }

    #[test]
    fn abandoning_a_charge_discards_the_card() {
        let mut c = fight(vec![DUMMY], &[SnareRoll, GuardRoll, GuardRoll, GuardRoll]);
        c.resolve_beat(good(slot(0)));
        assert_eq!(c.abandon_charge(), vec![CombatEvent::ChargeLost]);
        assert_eq!(c.hand()[0], None);
        assert_eq!(c.discard_pile(), 1);
        assert!(c.abandon_charge().is_empty());
    }

    #[test]
    fn a_charge_cannot_begin_on_a_reshuffle_beat() {
        let mut c = fight(vec![DUMMY], &[StickStrike, SnareRoll, GuardRoll, GuardRoll]);
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(good(slot(1)));
        assert!(c.charge().is_none());
    }

    // combat FR-012

    #[test]
    fn hp_loss_resets_groove_but_absorbed_damage_does_not() {
        let mut c = fight(vec![spec(EnemyKind::Skeleton, 3)], &[GuardRoll; 4]);
        c.resolve_beat(REST);
        assert_eq!((c.groove().tier(), c.groove().streak()), (1, 0));
        let mut c = fight(vec![spec(EnemyKind::Skeleton, 3)], &[GuardRoll; 4]);
        // A Perfect Guard Roll absorbs the whole Strike? 6 ≥ 5.
        c.resolve_beat(perfect(slot(0)));
        assert_eq!(c.groove().streak(), 1);
    }

    #[test]
    fn held_charge_beats_are_clean_and_misses_are_not() {
        let mut c = fight(vec![DUMMY], &[SnareRoll, GuardRoll, GuardRoll, GuardRoll]);
        c.resolve_beat(good(slot(0)));
        c.resolve_beat(BeatInput::Hold);
        assert_eq!(c.groove().streak(), 2);
        c.resolve_beat(BeatInput::Miss);
        assert_eq!(c.groove().streak(), 0);
    }

    // combat FR-013

    #[test]
    fn gold_is_base_times_the_groove_tier() {
        // Perch on 1, Fly on 2 and 3, Swoop on 4, so on the ground for beat 5.
        let weak = spec(EnemyKind::Bat, 3);
        let mut c = fight(
            vec![weak],
            &[
                GuardRoll,
                StickStrike,
                GuardRoll,
                GuardRoll,
                GuardRoll,
                GuardRoll,
            ],
        );
        rest_until(&mut c, 3);
        c.resolve_beat(perfect(slot(0))); // 6 block absorbs the Swoop
        assert_eq!(c.groove().tier(), 2);
        c.resolve_beat(perfect(slot(1)));
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    }

    // combat FR-015

    #[test]
    fn telegraphs_follow_the_row_and_the_next_beat() {
        let mut c = fight(
            vec![spec(EnemyKind::Skeleton, 3), spec(EnemyKind::Bat, 0)],
            &[GuardRoll; 4],
        );
        let t = c.telegraphs();
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].intent, Some(Intent::Strike));
        assert!(t[0].warning);
        assert_eq!(t[1].intent, Some(Intent::Fly));
        assert!(t[1].airborne);
        c.resolve_beat(perfect(slot(0)));
        let t = c.telegraphs();
        assert_eq!(t[0].intent, Some(Intent::Rattle));
        assert_eq!(t[0].next_damage, Some((4, 5)));
    }

    #[test]
    fn retargeting_does_nothing_after_the_outcome() {
        let mut c = Combat::with_draw_order(
            &room(vec![spec(EnemyKind::Skeleton, 3), DUMMY]),
            vec![GuardRoll; 4],
            5,
        );
        c.resolve_beat(REST);
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
        c.retarget(Side::Right);
        assert_eq!(c.target(), Some(EnemyId(0)));
    }

    #[test]
    fn beats_number_within_the_measure() {
        assert_eq!(
            (1..=9).map(beat_in_measure).collect::<Vec<_>>(),
            [1, 2, 3, 4, 1, 2, 3, 4, 1]
        );
    }
}
