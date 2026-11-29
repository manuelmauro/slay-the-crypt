//! Beat-stepped combat (combat, pure-beat-stepped-combat-core).

use std::collections::VecDeque;

use crate::card::{self, Card};
use crate::content::{BEATS_PER_MEASURE, Room};
use crate::enemy::{
    self, BAT_DAMAGE, Enemy, EnemyId, EnemyKind, Intent, SKELETON_DAMAGE, SPLAT_DAMAGE, Telegraph,
};
use crate::grid::{Dir, Pos};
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
    Arrow(Dir),
    Space,
    /// Releasing the held arrow of a charge.
    Release,
}

/// One beat's input, as judged by the timing layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeatInput {
    Miss,
    /// The middle beat of a charge, with the arrow still held (combat FR-014).
    Hold,
    Act {
        action: Action,
        grade: Grade,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Cleared { gold: u32 },
    Defeated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player {
    pub pos: Pos,
    pub hp: u32,
    pub block: u32,
}

/// Everything that happened on a beat, in order, for presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CombatEvent {
    Rested,
    PlayerMoved {
        from: Pos,
        to: Pos,
    },
    CardPlayed {
        card: Card,
    },
    ChargeStarted {
        dir: Dir,
    },
    ChargeLost,
    BlockGained {
        amount: u32,
    },
    BlockExpired,
    EnemyDamaged {
        enemy: EnemyId,
        amount: u32,
    },
    EnemyDied {
        enemy: EnemyId,
    },
    EnemyMoved {
        enemy: EnemyId,
        from: Pos,
        to: Pos,
    },
    EnemyPushed {
        enemy: EnemyId,
        from: Pos,
        to: Pos,
    },
    PlayerHit {
        by: EnemyId,
        amount: u32,
        absorbed: u32,
    },
    Splat {
        enemy: EnemyId,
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
    pub dir: Dir,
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
    /// Living enemies, in room order (combat FR-006).
    enemies: Vec<Enemy>,
    hand: [Option<Card>; HAND_SLOTS],
    selected: Option<usize>,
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
        let enemies = room
            .enemies
            .iter()
            .enumerate()
            .map(|(i, spec)| {
                if let EnemyKind::Bat { flight } = &spec.kind {
                    assert!(!flight.is_empty(), "a Bat needs a flight");
                }
                Enemy {
                    id: EnemyId(i),
                    kind: spec.kind.clone(),
                    pos: spec.at,
                    hp: spec.kind.max_hp(),
                }
            })
            .collect();
        let mut combat = Combat {
            player: Player {
                pos: room.player_start,
                hp,
                block: 0,
            },
            enemies,
            hand: [None; HAND_SLOTS],
            selected: None,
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

    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    pub fn enemy(&self, id: EnemyId) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.id == id)
    }

    pub fn hand(&self) -> &[Option<Card>; HAND_SLOTS] {
        &self.hand
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_card(&self) -> Option<Card> {
        self.selected.and_then(|s| self.hand[s])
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

    /// What each enemy will do on the next beat (combat FR-015).
    pub fn telegraphs(&self) -> Vec<Telegraph> {
        let next = self.beat + 1;
        let player = self.player.pos;
        self.enemies
            .iter()
            .map(|e| {
                let (intent, warning) = match &e.kind {
                    EnemyKind::Bat { flight } => {
                        let d = enemy::bat_direction(flight, next);
                        (Intent::Fly(d), e.pos.step(d) == Some(player))
                    }
                    EnemyKind::Skeleton { phase } => {
                        if !enemy::skeleton_steps(*phase, next) {
                            (Intent::Pause, false)
                        } else if e.pos.is_adjacent(player) {
                            (Intent::Strike, true)
                        } else {
                            (Intent::Step, false)
                        }
                    }
                    EnemyKind::GreenSlime => match beat_in_measure(next) {
                        3 => (Intent::WindUp, false),
                        4 => (
                            Intent::Splat,
                            enemy::splat_tiles(e.pos).any(|t| t == player),
                        ),
                        _ => (Intent::Idle, false),
                    },
                };
                Telegraph {
                    enemy: e.id,
                    intent,
                    warning,
                }
            })
            .collect()
    }

    /// Selects or deselects a slot (combat FR-005).
    pub fn select(&mut self, slot: usize) {
        if self.charge.is_some()
            || self.outcome.is_some()
            || self.hand.get(slot).copied().flatten().is_none()
        {
            return;
        }
        self.selected = if self.selected == Some(slot) {
            None
        } else {
            Some(slot)
        };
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

        // 3. Each living enemy, in room order.
        let ids: Vec<EnemyId> = self.enemies.iter().map(|e| e.id).collect();
        for id in ids {
            self.enemy_action(id, &mut log);
            if self.outcome.is_some() {
                return log.events;
            }
        }

        // 4. Block (combat FR-011) and the fill bonus
        //    (drummer-starter-deck FR-004) expire at the end of the measure.
        if beat_in_measure(self.beat) == BEATS_PER_MEASURE {
            if self.player.block > 0 {
                self.player.block = 0;
                log.events.push(CombatEvent::BlockExpired);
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

        if reshuffle_now {
            match action {
                Action::Arrow(d) => self.move_player(d, &mut log.events),
                Action::Space => log.events.push(CombatEvent::Rested),
                Action::Release => {}
            }
            return;
        }

        let selected = self.selected.and_then(|s| self.hand[s].map(|c| (s, c)));
        match (action, selected) {
            (Action::Arrow(d), Some((slot, card))) => match card {
                Card::StickStrike | Card::KickDrum => match self.enemy_toward(d) {
                    Some(target) => self.play_attack(slot, card, target, d, perfect, log),
                    None => self.move_player(d, &mut log.events),
                },
                Card::DrumFill => self.play_drum_fill(slot, d, perfect, &mut log.events),
                Card::SnareRoll => {
                    self.charge = Some(Charge {
                        slot,
                        dir: d,
                        start: self.beat,
                    });
                    log.events.push(CombatEvent::ChargeStarted { dir: d });
                }
                Card::GuardRoll => self.move_player(d, &mut log.events),
            },
            (Action::Arrow(d), None) => self.move_player(d, &mut log.events),
            (Action::Space, Some((slot, Card::GuardRoll))) => {
                self.spend(slot, &mut log.events);
                let amount = card::GUARD_BLOCK + if perfect { card::GUARD_PERFECT } else { 0 };
                self.player.block += amount;
                log.events.push(CombatEvent::BlockGained { amount });
            }
            (Action::Space, _) => log.events.push(CombatEvent::Rested),
            (Action::Release, _) => {}
        }
    }

    fn move_player(&mut self, d: Dir, events: &mut Vec<CombatEvent>) {
        let from = self.player.pos;
        if let Some(to) = from.step(d).filter(|&t| self.is_free(t)) {
            self.player.pos = to;
            events.push(CombatEvent::PlayerMoved { from, to });
        }
    }

    /// Plays Stick Strike or Kick Drum at `target` (drummer-starter-deck FR-001, FR-002).
    fn play_attack(
        &mut self,
        slot: usize,
        card: Card,
        target: EnemyId,
        d: Dir,
        perfect: bool,
        log: &mut BeatLog,
    ) {
        self.spend(slot, &mut log.events);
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
        let amount = base + if perfect { bonus } else { 0 } + self.take_fill_bonus();
        let survived = self.damage_enemy(target, amount, log);
        if card == Card::KickDrum && downbeat && survived {
            self.push(target, d, &mut log.events);
        }
    }

    /// Kick Drum's push (drummer-starter-deck FR-002).
    fn push(&mut self, id: EnemyId, d: Dir, events: &mut Vec<CombatEvent>) {
        let Some(from) = self.enemy(id).map(|e| e.pos) else {
            return;
        };
        if let Some(to) = from.step(d).filter(|&t| self.is_free(t)) {
            self.enemy_mut(id).pos = to;
            events.push(CombatEvent::EnemyPushed {
                enemy: id,
                from,
                to,
            });
        }
    }

    /// drummer-starter-deck FR-004.
    fn play_drum_fill(
        &mut self,
        slot: usize,
        d: Dir,
        perfect: bool,
        events: &mut Vec<CombatEvent>,
    ) {
        self.spend(slot, events);
        let from = self.player.pos;
        for _ in 0..card::FILL_DASH {
            match self.player.pos.step(d).filter(|&t| self.is_free(t)) {
                Some(to) => self.player.pos = to,
                None => break,
            }
        }
        if self.player.pos != from {
            events.push(CombatEvent::PlayerMoved {
                from,
                to: self.player.pos,
            });
        }
        self.fill = Some(if perfect {
            card::FILL_BONUS_PERFECT
        } else {
            card::FILL_BONUS
        });
    }

    /// Snare Roll's release (combat FR-014, drummer-starter-deck FR-003).
    fn release_charge(&mut self, charge: Charge, perfect: bool, log: &mut BeatLog) {
        self.charge = None;
        self.spend(charge.slot, &mut log.events);
        let amount = card::SNARE_DAMAGE
            + if perfect { card::SNARE_PERFECT } else { 0 }
            + self.take_fill_bonus();
        for tile in snare_tiles(self.player.pos, charge.dir) {
            if let Some(id) = self.enemy_at(tile) {
                self.damage_enemy(id, amount, log);
                if self.outcome.is_some() {
                    return;
                }
            }
        }
    }

    fn lose_charge(&mut self, events: &mut Vec<CombatEvent>) {
        if let Some(charge) = self.charge.take() {
            if let Some(card) = self.hand[charge.slot].take() {
                self.discard.push(card);
            }
            self.selected = None;
            events.push(CombatEvent::ChargeLost);
        }
    }

    /// Moves a slot's card to the discard pile (combat FR-008).
    fn spend(&mut self, slot: usize, events: &mut Vec<CombatEvent>) {
        if let Some(card) = self.hand[slot].take() {
            self.discard.push(card);
            events.push(CombatEvent::CardPlayed { card });
        }
        self.selected = None;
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
        let Some(enemy) = self.enemy(id).cloned() else {
            return;
        };
        let player = self.player.pos;
        match &enemy.kind {
            EnemyKind::Bat { flight } => {
                let d = enemy::bat_direction(flight, self.beat);
                match enemy.pos.step(d) {
                    Some(t) if t == player => self.damage_player(id, BAT_DAMAGE, log),
                    Some(t) if self.enemy_at(t).is_none() => self.move_enemy(id, t, log),
                    _ => {}
                }
            }
            EnemyKind::Skeleton { phase } => {
                if !enemy::skeleton_steps(*phase, self.beat) {
                    return;
                }
                if enemy.pos.is_adjacent(player) {
                    self.damage_player(id, SKELETON_DAMAGE, log);
                } else if let Some(t) = enemy::skeleton_step(enemy.pos, player, |p| self.is_free(p))
                {
                    self.move_enemy(id, t, log);
                }
            }
            EnemyKind::GreenSlime => {
                if beat_in_measure(self.beat) != BEATS_PER_MEASURE {
                    return;
                }
                log.events.push(CombatEvent::Splat { enemy: id });
                for tile in enemy::splat_tiles(enemy.pos) {
                    if tile == self.player.pos {
                        self.damage_player(id, SPLAT_DAMAGE, log);
                    } else if let Some(other) = self.enemy_at(tile) {
                        self.damage_enemy(other, SPLAT_DAMAGE, log);
                    }
                    if self.outcome.is_some() {
                        return;
                    }
                }
            }
        }
    }

    fn move_enemy(&mut self, id: EnemyId, to: Pos, log: &mut BeatLog) {
        let enemy = self.enemy_mut(id);
        let from = enemy.pos;
        enemy.pos = to;
        log.events.push(CombatEvent::EnemyMoved {
            enemy: id,
            from,
            to,
        });
    }

    // Damage (combat FR-009).

    fn damage_player(&mut self, by: EnemyId, amount: u32, log: &mut BeatLog) {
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
        self.enemies.retain(|e| e.id != id);
        log.events.push(CombatEvent::EnemyDied { enemy: id });
        if self.enemies.is_empty() {
            let gold = self.base_gold * u32::from(self.groove.tier());
            self.outcome = Some(Outcome::Cleared { gold });
            log.events.push(CombatEvent::RoomCleared { gold });
        }
        false
    }

    // Board queries.

    fn enemy_mut(&mut self, id: EnemyId) -> &mut Enemy {
        self.enemies
            .iter_mut()
            .find(|e| e.id == id)
            .expect("enemy ids refer to living enemies")
    }

    pub fn enemy_at(&self, tile: Pos) -> Option<EnemyId> {
        self.enemies.iter().find(|e| e.pos == tile).map(|e| e.id)
    }

    fn enemy_toward(&self, d: Dir) -> Option<EnemyId> {
        self.player.pos.step(d).and_then(|t| self.enemy_at(t))
    }

    fn is_free(&self, tile: Pos) -> bool {
        tile != self.player.pos && self.enemy_at(tile).is_none()
    }
}

/// The three tiles in front of `from` facing `d` (drummer-starter-deck FR-003).
pub fn snare_tiles(from: Pos, d: Dir) -> Vec<Pos> {
    let Some(front) = from.step(d) else {
        return Vec::new();
    };
    let [a, b] = d.perpendicular();
    [Some(front), front.step(a), front.step(b)]
        .into_iter()
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card::*;
    use crate::enemy::{EnemySpec, SkeletonPhase};

    fn room(player: Pos, enemies: Vec<EnemySpec>) -> Room {
        Room {
            name: "test",
            base_gold: 10,
            player_start: player,
            enemies,
        }
    }

    fn p(c: char, r: u8) -> Pos {
        Pos::at(c, r)
    }

    fn bat(at: Pos, flight: &[Dir]) -> EnemySpec {
        EnemySpec {
            kind: EnemyKind::Bat {
                flight: flight.to_vec(),
            },
            at,
        }
    }

    /// A Bat flying into a wall: it never moves and never hits anyone.
    fn dummy(at: Pos, wall: Dir) -> EnemySpec {
        bat(at, &[wall])
    }

    fn skeleton(at: Pos, phase: SkeletonPhase) -> EnemySpec {
        EnemySpec {
            kind: EnemyKind::Skeleton { phase },
            at,
        }
    }

    fn slime(at: Pos) -> EnemySpec {
        EnemySpec {
            kind: EnemyKind::GreenSlime,
            at,
        }
    }

    fn fight(room: Room, order: &[Card]) -> Combat {
        Combat::with_draw_order(&room, order.to_vec(), 30)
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
    const UP: Action = Action::Arrow(Dir::Up);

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

    // combat FR-005

    #[test]
    fn selecting_toggles_and_ignores_empty_or_unknown_slots() {
        let mut c = fight(
            room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]),
            &[StickStrike, GuardRoll, KickDrum],
        );
        c.select(0);
        assert_eq!(c.selected(), Some(0));
        c.select(2);
        assert_eq!(c.selected(), Some(2));
        c.select(2);
        assert_eq!(c.selected(), None);
        c.select(3); // empty: only three cards in the deck
        c.select(9);
        assert_eq!(c.selected(), None);
    }

    // combat FR-006

    #[test]
    fn the_player_acts_before_enemies() {
        // Wrong-answer: enemies first, so the Skeleton hits even when it dies.
        // Ruled-out-by: the paired case, where the Skeleton survives and hits.
        let r = || {
            room(
                p('C', 5),
                vec![skeleton(p('C', 4), SkeletonPhase::StepFirst)],
            )
        };
        let mut kill = fight(r(), &[KickDrum, GuardRoll, GuardRoll, GuardRoll]);
        kill.select(0);
        kill.resolve_beat(perfect(UP)); // downbeat: 7 + 2 = 9 ≥ 8
        assert_eq!(kill.outcome(), Some(Outcome::Cleared { gold: 10 }));
        assert_eq!(kill.player().hp, 30);

        let mut survive = fight(r(), &[StickStrike, GuardRoll, GuardRoll, GuardRoll]);
        survive.select(0);
        survive.resolve_beat(perfect(UP)); // 6 < 8
        assert_eq!(hp_of(&survive, 0), Some(2));
        assert_eq!(survive.player().hp, 26);
    }

    #[test]
    fn enemies_act_in_room_order() {
        // Two Bats want the same tile; the first listed gets it.
        // Wrong-answer: the later Bat moving first.
        let r = room(
            p('E', 5),
            vec![bat(p('B', 2), &[Dir::Right]), bat(p('D', 2), &[Dir::Left])],
        );
        let mut c = fight(r, &[GuardRoll; 4]);
        c.resolve_beat(REST);
        assert_eq!(c.enemy(EnemyId(0)).unwrap().pos, p('C', 2));
        assert_eq!(c.enemy(EnemyId(1)).unwrap().pos, p('D', 2));
    }

    // combat FR-007

    #[test]
    fn an_attack_with_nothing_in_reach_moves_and_stays_selected() {
        let mut c = fight(
            room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]),
            &[StickStrike, GuardRoll, GuardRoll, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.player().pos, p('C', 4));
        assert_eq!(c.selected(), Some(0));
        assert_eq!(c.hand()[0], Some(StickStrike));
    }

    #[test]
    fn space_with_an_attack_selected_rests_and_keeps_it() {
        let mut c = fight(
            room(p('A', 2), vec![dummy(p('A', 1), Dir::Up)]),
            &[StickStrike, GuardRoll, GuardRoll, GuardRoll],
        );
        c.select(0);
        let events = c.resolve_beat(REST);
        assert!(events.contains(&CombatEvent::Rested));
        assert_eq!(c.selected(), Some(0));
        assert_eq!(hp_of(&c, 0), Some(4));
    }

    #[test]
    fn a_skill_selected_does_not_stop_arrows_moving() {
        let mut c = fight(
            room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]),
            &[GuardRoll, GuardRoll, GuardRoll, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(Action::Arrow(Dir::Left)));
        assert_eq!(c.player().pos, p('B', 5));
        assert_eq!(c.selected(), Some(0));
        assert_eq!(c.player().block, 0);
    }

    #[test]
    fn moving_into_an_enemy_or_off_the_board_stays_put_and_is_clean() {
        let mut c = fight(
            room(p('A', 2), vec![dummy(p('A', 1), Dir::Up)]),
            &[GuardRoll; 4],
        );
        c.resolve_beat(good(UP)); // nothing selected: a bump, not an attack
        assert_eq!(c.player().pos, p('A', 2));
        assert_eq!(hp_of(&c, 0), Some(4));
        c.resolve_beat(good(Action::Arrow(Dir::Left)));
        assert_eq!(c.player().pos, p('A', 2));
        assert_eq!(c.groove().streak(), 2);
    }

    // combat FR-008

    #[test]
    fn an_empty_draw_pile_costs_one_reshuffle_beat() {
        let mut c = fight(
            room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]),
            &[GuardRoll; 6],
        );
        for beat in 1..=3 {
            c.select(0);
            let events = c.resolve_beat(REST);
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e, CombatEvent::BlockGained { .. })),
                "beat {beat} plays Guard Roll"
            );
        }
        // Beat 3 emptied slot 0 with nothing left to draw.
        assert_eq!(c.hand()[0], None);
        assert!(c.reshuffle_next());

        // Beat 4 is the reshuffle beat: Space with Guard Roll selected rests.
        // Wrong-answer: the card is played anyway.
        c.select(1);
        let events = c.resolve_beat(REST);
        assert!(events.contains(&CombatEvent::Rested));
        assert!(events.contains(&CombatEvent::Reshuffled));
        assert_eq!(c.hand(), &[Some(GuardRoll); 4]);
        assert_eq!(c.draw_pile(), 2);
        assert_eq!(c.discard_pile(), 0);
        assert!(!c.reshuffle_next());
        assert_eq!(c.groove().tier(), 2); // the reshuffle beat was clean
    }

    #[test]
    fn on_a_reshuffle_beat_arrows_only_move() {
        let mut c = fight(
            room(p('A', 2), vec![dummy(p('A', 1), Dir::Up)]),
            &[StickStrike, GuardRoll, GuardRoll, GuardRoll],
        );
        c.select(1);
        c.resolve_beat(REST); // plays Guard Roll; nothing to draw
        assert!(c.reshuffle_next());
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(hp_of(&c, 0), Some(4), "no attack on a reshuffle beat");
        assert_eq!(c.player().pos, p('A', 2), "the tile is occupied");
        assert!(!c.reshuffle_next(), "the reshuffle refilled the hand");
        c.resolve_beat(good(Action::Arrow(Dir::Right)));
        assert_eq!(c.player().pos, p('B', 2));
    }

    #[test]
    fn a_reshuffle_beat_with_no_input_is_a_miss() {
        let mut c = fight(
            room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]),
            &[GuardRoll; 4],
        );
        for _ in 0..4 {
            c.resolve_beat(REST);
        }
        assert_eq!(c.groove().tier(), 2);
        c.select(0);
        c.resolve_beat(REST);
        assert!(c.reshuffle_next());
        c.resolve_beat(BeatInput::Miss);
        assert_eq!(c.groove().tier(), 1);
        assert_eq!(c.hand(), &[Some(GuardRoll); 4]);
    }

    // combat FR-009, FR-011, FR-012

    #[test]
    fn block_absorbs_first_and_only_the_rest_costs_hp_and_groove() {
        // 2 + 4 = 6 damage into 4 block: 2 HP lost, Groove reset.
        let r = room(
            p('C', 5),
            vec![
                bat(p('C', 4), &[Dir::Down]),
                skeleton(p('B', 5), SkeletonPhase::StepFirst),
            ],
        );
        let mut c = fight(r, &[GuardRoll; 4]);
        for _ in 0..4 {
            c.resolve_beat(BeatInput::Miss); // build nothing, but test the reset below
        }
        let mut c2 = c.clone();
        c.select(0);
        c.resolve_beat(good(Action::Space));
        assert_eq!(c.player().block, 0);
        assert_eq!(c.player().hp, 30 - 4 * 2 - 4 * 2 - 2);
        assert_eq!(c.groove(), Groove::default());
        // Paired: Perfect gives 6 block, which absorbs all 6: no HP lost.
        c2.select(0);
        let hp = c2.player().hp;
        c2.resolve_beat(perfect(Action::Space));
        assert_eq!(c2.player().hp, hp);
    }

    #[test]
    fn fully_absorbed_damage_keeps_groove() {
        let r = room(p('C', 5), vec![bat(p('C', 4), &[Dir::Down])]);
        let mut c = fight(r, &[GuardRoll; 8]);
        for _ in 0..3 {
            c.select(0);
            c.resolve_beat(perfect(Action::Space));
        }
        assert_eq!(c.player().hp, 30);
        assert_eq!(c.groove().streak(), 3);
    }

    #[test]
    fn block_expires_at_the_end_of_beat_four_not_before() {
        let r = room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]);
        let mut c = fight(r, &[GuardRoll; 6]);
        c.resolve_beat(REST);
        c.resolve_beat(REST);
        c.select(0);
        c.resolve_beat(perfect(Action::Space)); // beat 3
        assert_eq!(c.player().block, 6);
        let events = c.resolve_beat(REST); // beat 4
        assert_eq!(c.player().block, 0);
        assert!(events.contains(&CombatEvent::BlockExpired));
    }

    #[test]
    fn block_gained_adds_to_block_held() {
        let r = room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]);
        let mut c = fight(r, &[GuardRoll; 6]);
        c.select(0);
        c.resolve_beat(good(Action::Space));
        c.select(1);
        c.resolve_beat(perfect(Action::Space));
        assert_eq!(c.player().block, 10);
    }

    // combat FR-013

    #[test]
    fn gold_is_base_times_the_tier_when_the_last_enemy_dies() {
        let r = room(p('A', 2), vec![dummy(p('A', 1), Dir::Up)]);
        let mut c = fight(r, &[StickStrike, GuardRoll, GuardRoll, GuardRoll]);
        for _ in 0..4 {
            c.resolve_beat(REST);
        }
        c.select(0);
        c.resolve_beat(perfect(UP));
        assert_eq!(c.outcome(), Some(Outcome::Cleared { gold: 20 }));
    }

    #[test]
    fn nothing_resolves_after_the_room_ends() {
        let r = room(p('C', 5), vec![bat(p('C', 4), &[Dir::Down])]);
        let mut c = Combat::with_draw_order(&r, vec![GuardRoll; 4], 2);
        let events = c.resolve_beat(REST);
        assert!(events.contains(&CombatEvent::PlayerDefeated));
        assert_eq!(c.outcome(), Some(Outcome::Defeated));
        assert_eq!(c.player().hp, 0);
        assert!(c.resolve_beat(REST).is_empty());
        assert_eq!(c.beat(), 1);
    }

    // combat FR-014, drummer-starter-deck FR-003

    fn snare_room() -> Room {
        // Bats against the top wall and a Slime: the three tiles above C2,
        // plus a dummy that keeps the room open.
        room(
            p('C', 2),
            vec![
                dummy(p('B', 1), Dir::Up),
                slime(p('C', 1)),
                dummy(p('D', 1), Dir::Up),
                dummy(p('A', 5), Dir::Down),
            ],
        )
    }

    fn charged(grade_on_release: Grade) -> (Combat, Vec<CombatEvent>) {
        let mut c = fight(
            snare_room(),
            &[SnareRoll, StickStrike, StickStrike, StickStrike, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.charge().map(|ch| ch.dir), Some(Dir::Up));
        c.resolve_beat(BeatInput::Hold);
        let events = c.resolve_beat(BeatInput::Act {
            action: Action::Release,
            grade: grade_on_release,
        });
        (c, events)
    }

    #[test]
    fn snare_roll_hits_the_three_tiles_in_front() {
        // Good release: 5 each. The Bats (4) die, the Slime (6) is left on 1.
        // Wrong-answer: only the front tile is hit, or the bonus applies on Good.
        let (c, events) = charged(Grade::Good);
        assert_eq!(damage_dealt(&events), vec![5, 5, 5]);
        assert_eq!(hp_of(&c, 1), Some(1));
        assert_eq!(hp_of(&c, 0), None);
        assert_eq!(hp_of(&c, 2), None);
        assert_eq!(c.hand()[0], Some(GuardRoll), "the slot is refilled");
        assert_eq!(c.charge(), None);
        assert_eq!(c.groove().streak(), 3, "the held beat is clean");
    }

    #[test]
    fn a_perfect_release_adds_two_to_each_tile() {
        let (c, events) = charged(Grade::Perfect);
        assert_eq!(damage_dealt(&events), vec![7, 7, 7]);
        assert_eq!(hp_of(&c, 1), None);
    }

    #[test]
    fn selection_is_locked_during_a_charge() {
        let mut c = fight(
            snare_room(),
            &[SnareRoll, StickStrike, GuardRoll, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        c.select(1);
        assert_eq!(c.selected(), Some(0));
    }

    #[test]
    fn missing_the_release_beat_loses_the_card_unplayed() {
        let mut c = fight(
            snare_room(),
            &[SnareRoll, StickStrike, StickStrike, StickStrike, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        c.resolve_beat(BeatInput::Hold);
        let events = c.resolve_beat(BeatInput::Miss);
        assert!(events.contains(&CombatEvent::ChargeLost));
        assert!(damage_dealt(&events).is_empty());
        assert_eq!(c.discard_pile(), 1);
        assert_eq!(c.hand()[0], Some(GuardRoll));
        assert_eq!(c.selected(), None);
    }

    #[test]
    fn releasing_on_the_middle_beat_loses_the_charge() {
        let mut c = fight(
            snare_room(),
            &[SnareRoll, StickStrike, StickStrike, StickStrike, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        let events = c.resolve_beat(good(Action::Release));
        assert!(events.contains(&CombatEvent::ChargeLost));
        assert!(damage_dealt(&events).is_empty());
    }

    #[test]
    fn abandoning_between_beats_discards_and_empties_the_slot() {
        let mut c = fight(
            snare_room(),
            &[SnareRoll, StickStrike, StickStrike, StickStrike, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.abandon_charge(), vec![CombatEvent::ChargeLost]);
        assert_eq!(c.hand()[0], None);
        assert_eq!(c.charge(), None);
        c.resolve_beat(BeatInput::Miss);
        assert_eq!(c.hand()[0], Some(GuardRoll), "refilled on the next beat");
    }

    #[test]
    fn snare_tiles_skip_the_edge_of_the_board() {
        assert_eq!(snare_tiles(p('A', 1), Dir::Up), vec![]);
        assert_eq!(snare_tiles(p('A', 2), Dir::Up), vec![p('A', 1), p('B', 1)]);
        assert_eq!(
            snare_tiles(p('C', 3), Dir::Left),
            vec![p('B', 3), p('B', 2), p('B', 4)]
        );
    }

    // drummer-starter-deck FR-002

    #[test]
    fn kick_on_the_downbeat_deals_seven_and_pushes() {
        let r = room(
            p('C', 5),
            vec![skeleton(p('C', 4), SkeletonPhase::PauseFirst)],
        );
        let mut c = fight(r, &[KickDrum, GuardRoll, GuardRoll, GuardRoll]);
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(
            c.enemy(EnemyId(0)).map(|e| (e.pos, e.hp)),
            Some((p('C', 3), 1))
        );
    }

    #[test]
    fn kick_off_the_downbeat_deals_three_and_does_not_push() {
        let r = room(
            p('C', 5),
            vec![skeleton(p('C', 4), SkeletonPhase::PauseFirst)],
        );
        let mut c = fight(r, &[KickDrum, GuardRoll, GuardRoll, GuardRoll]);
        c.resolve_beat(REST);
        c.select(0);
        let events = c.resolve_beat(perfect(UP));
        assert_eq!(damage_dealt(&events), vec![5]);
        assert_eq!(
            c.enemy(EnemyId(0)).map(|e| (e.pos, e.hp)),
            Some((p('C', 4), 3))
        );
    }

    #[test]
    fn kick_cannot_push_into_a_wall_or_an_enemy() {
        let r = room(
            p('C', 2),
            vec![
                skeleton(p('C', 1), SkeletonPhase::PauseFirst),
                skeleton(p('B', 2), SkeletonPhase::PauseFirst),
                dummy(p('A', 2), Dir::Left),
            ],
        );
        let mut c = fight(r, &[KickDrum, KickDrum, GuardRoll, GuardRoll]);
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(
            c.enemy(EnemyId(0)).map(|e| (e.pos, e.hp)),
            Some((p('C', 1), 1))
        );
        // B2 pushed left would land on the dummy on A2.
        for _ in 0..3 {
            c.resolve_beat(REST);
        }
        c.select(1);
        c.resolve_beat(good(Action::Arrow(Dir::Left))); // beat 5, a downbeat
        assert_eq!(c.enemy(EnemyId(1)).map(|e| e.pos), Some(p('B', 2)));
    }

    // drummer-starter-deck FR-004

    fn fill_room() -> Room {
        // The player on B1: Up is a wall, Slimes left and right.
        room(p('B', 1), vec![slime(p('A', 1)), slime(p('C', 1))])
    }

    #[test]
    fn drum_fill_is_played_even_when_it_cannot_move_and_bonuses_one_attack() {
        let mut c = fight(
            fill_room(),
            &[
                DrumFill,
                StickStrike,
                StickStrike,
                GuardRoll,
                GuardRoll,
                GuardRoll,
            ],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.player().pos, p('B', 1));
        assert_eq!(c.fill_bonus(), Some(3));
        c.select(1);
        let first = c.resolve_beat(good(Action::Arrow(Dir::Left)));
        c.select(2);
        let second = c.resolve_beat(good(Action::Arrow(Dir::Right)));
        assert_eq!(damage_dealt(&first), vec![7]);
        assert_eq!(damage_dealt(&second), vec![4]);
    }

    #[test]
    fn a_perfect_drum_fill_gives_five() {
        let mut c = fight(
            fill_room(),
            &[DrumFill, StickStrike, StickStrike, GuardRoll],
        );
        c.select(0);
        c.resolve_beat(perfect(UP));
        assert_eq!(c.fill_bonus(), Some(5));
    }

    #[test]
    fn the_fill_bonus_expires_at_the_end_of_the_measure() {
        let run = |attack_beat: u32| {
            let mut c = fight(
                fill_room(),
                &[
                    DrumFill,
                    StickStrike,
                    GuardRoll,
                    GuardRoll,
                    GuardRoll,
                    GuardRoll,
                ],
            );
            c.resolve_beat(REST);
            c.resolve_beat(REST);
            c.select(0);
            c.resolve_beat(good(UP)); // beat 3
            while c.beat() + 1 < attack_beat {
                c.resolve_beat(REST);
            }
            c.select(1);
            damage_dealt(&c.resolve_beat(good(Action::Arrow(Dir::Right))))
        };
        assert_eq!(run(4), vec![7]);
        assert_eq!(run(5), vec![4]);
    }

    #[test]
    fn drum_fill_stops_before_an_occupied_tile() {
        let r = room(p('C', 5), vec![dummy(p('C', 3), Dir::Left)]);
        let mut c = fight(r, &[DrumFill, GuardRoll, GuardRoll, GuardRoll]);
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.player().pos, p('C', 4));
        let r = room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]);
        let mut c = fight(r, &[DrumFill, GuardRoll, GuardRoll, GuardRoll]);
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.player().pos, p('C', 3));
    }

    // basement-enemies FR-001..FR-003

    #[test]
    fn a_bat_flying_into_the_player_hits_and_stays() {
        let r = room(p('C', 5), vec![bat(p('C', 4), &[Dir::Down])]);
        let mut c = fight(r, &[GuardRoll; 4]);
        c.resolve_beat(REST);
        assert_eq!(c.player().hp, 28);
        assert_eq!(c.enemy(EnemyId(0)).unwrap().pos, p('C', 4));
    }

    #[test]
    fn a_bat_blocked_by_another_enemy_stays() {
        let r = room(
            p('E', 5),
            vec![bat(p('B', 2), &[Dir::Right]), dummy(p('C', 2), Dir::Up)],
        );
        let mut c = fight(r, &[GuardRoll; 4]);
        c.resolve_beat(REST);
        assert_eq!(c.enemy(EnemyId(0)).unwrap().pos, p('B', 2));
    }

    #[test]
    fn an_adjacent_skeleton_strikes_instead_of_stepping() {
        let r = room(
            p('C', 5),
            vec![skeleton(p('C', 4), SkeletonPhase::StepFirst)],
        );
        let mut c = fight(r, &[GuardRoll; 4]);
        c.resolve_beat(REST);
        assert_eq!(c.player().hp, 26);
        assert_eq!(c.enemy(EnemyId(0)).unwrap().pos, p('C', 4));
        c.resolve_beat(REST); // Pause
        assert_eq!(c.player().hp, 26);
    }

    #[test]
    fn splat_hits_the_player_and_enemies_on_beat_four() {
        let r = room(
            p('B', 4),
            vec![slime(p('B', 3)), dummy(p('A', 3), Dir::Left)],
        );
        let mut c = fight(r, &[GuardRoll; 4]);
        for _ in 0..3 {
            c.resolve_beat(REST);
        }
        assert_eq!(c.player().hp, 30);
        c.resolve_beat(REST);
        assert_eq!(c.player().hp, 27);
        assert_eq!(hp_of(&c, 1), Some(1));
    }

    // combat FR-015

    #[test]
    fn telegraphs_show_next_beat_and_warn_when_they_would_hit() {
        let r = room(
            p('C', 4),
            vec![
                skeleton(p('C', 3), SkeletonPhase::StepFirst),
                bat(p('B', 5), &[Dir::Up, Dir::Right]),
                slime(p('D', 4)),
            ],
        );
        let mut c = fight(r, &[GuardRoll; 4]);
        let t = c.telegraphs();
        assert_eq!((t[0].intent, t[0].warning), (Intent::Strike, true));
        assert_eq!((t[1].intent, t[1].warning), (Intent::Fly(Dir::Up), false));
        assert_eq!((t[2].intent, t[2].warning), (Intent::Idle, false));
        c.resolve_beat(perfect(Action::Space)); // beat 1
        let t = c.telegraphs();
        assert_eq!((t[0].intent, t[0].warning), (Intent::Pause, false));
        assert_eq!((t[1].intent, t[1].warning), (Intent::Fly(Dir::Right), true));
        assert_eq!(t[2].intent, Intent::Idle);
        c.resolve_beat(perfect(Action::Space)); // beat 2
        assert_eq!(c.telegraphs()[2].intent, Intent::WindUp);
        c.resolve_beat(perfect(Action::Space)); // beat 3
        let t = c.telegraphs();
        assert_eq!((t[2].intent, t[2].warning), (Intent::Splat, true));
    }

    #[test]
    fn selected_card_is_the_card_in_the_selected_slot() {
        let mut c = fight(
            room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]),
            &[GuardRoll, KickDrum, GuardRoll, GuardRoll],
        );
        assert_eq!(c.selected_card(), None);
        c.select(1);
        assert_eq!(c.selected_card(), Some(KickDrum));
    }

    #[test]
    fn a_splat_telegraph_warns_only_when_the_player_is_adjacent() {
        let r = room(p('E', 5), vec![slime(p('B', 3))]);
        let mut c = fight(r, &[GuardRoll; 4]);
        for _ in 0..3 {
            c.resolve_beat(REST);
        }
        let t = c.telegraphs();
        assert_eq!((t[0].intent, t[0].warning), (Intent::Splat, false));
    }

    #[test]
    fn block_only_expires_when_there_is_block() {
        let r = room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]);
        let mut c = fight(r, &[GuardRoll; 4]);
        let mut events = Vec::new();
        for _ in 0..4 {
            events.extend(c.resolve_beat(REST));
        }
        assert!(!events.contains(&CombatEvent::BlockExpired));
    }

    #[test]
    fn drum_fill_reports_a_move_only_when_it_moves() {
        let mut c = fight(fill_room(), &[DrumFill, GuardRoll, GuardRoll, GuardRoll]);
        c.select(0);
        let events = c.resolve_beat(good(UP));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CombatEvent::PlayerMoved { .. }))
        );
        let r = room(p('C', 5), vec![dummy(p('A', 1), Dir::Up)]);
        let mut c = fight(r, &[DrumFill, GuardRoll, GuardRoll, GuardRoll]);
        c.select(0);
        let events = c.resolve_beat(good(UP));
        assert!(events.contains(&CombatEvent::PlayerMoved {
            from: p('C', 5),
            to: p('C', 3)
        }));
    }

    #[test]
    fn the_fill_bonus_adds_to_every_tile_of_a_snare_roll() {
        // Drum Fill up into the Slime on C1 cannot move but grants +3; the
        // charge then starts on beat 2 and releases on beat 4, same measure.
        // Wrong-answer: the bonus subtracted, or applied to one tile only.
        let mut c = fight(
            snare_room(),
            &[
                DrumFill, SnareRoll, GuardRoll, GuardRoll, GuardRoll, GuardRoll,
            ],
        );
        c.select(0);
        c.resolve_beat(good(UP));
        assert_eq!(c.player().pos, p('C', 2));
        c.select(1);
        c.resolve_beat(good(UP));
        c.resolve_beat(BeatInput::Hold);
        let events = c.resolve_beat(good(Action::Release));
        assert_eq!(damage_dealt(&events), vec![8, 8, 8]);
        assert_eq!(c.fill_bonus(), None);
    }
}
