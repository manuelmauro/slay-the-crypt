//! The in-room screen: board, telegraphs, hand, HUD and feedback
//! (demo FR-009, FR-010; combat FR-015, FR-016; beat-and-timing FR-013, FR-014).

use std::collections::VecDeque;

use bevy::prelude::*;
use crypt_core::card::{Card, CardKind};
use crypt_core::combat::{BeatInput, CombatEvent, Grade, HAND_SLOTS, snare_tiles};
use crypt_core::content::{BEAT_SECONDS, BEATS_PER_MEASURE, PLAYER_MAX_HP};
use crypt_core::encounter::Step;
use crypt_core::enemy::{EnemyId, Intent, splat_tiles};
use crypt_core::grid::{Dir, Pos, SIZE};

use crate::art::{Art, Icon};
use crate::conductor::{Conductor, Settings};
use crate::run::{AppState, RoomCleared, RoomStep, RunState};
use crate::ui::{self, palette};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Run), spawn_hud)
            .add_systems(
                Update,
                (
                    collect_feedback,
                    draw_board,
                    draw_hand,
                    draw_top_bar,
                    draw_side,
                    draw_overlay,
                )
                    .chain()
                    .run_if(in_state(AppState::Run))
                    .run_if(resource_exists::<RunState>),
            );
    }
}

const CELL: f32 = 92.0;
const GRADE_SECONDS: f64 = 0.45;
const FLASH_SECONDS: f64 = 0.18;
const LOG_LINES: usize = 9;

#[derive(Resource, Default)]
struct Feedback {
    /// Label, colour and real time of the last graded beat.
    grade: Option<(&'static str, Color, f64)>,
    flashes: Vec<(Pos, f64)>,
    log: VecDeque<String>,
}

impl Feedback {
    fn say(&mut self, line: String) {
        self.log.push_back(line);
        while self.log.len() > LOG_LINES {
            self.log.pop_front();
        }
    }
}

#[derive(Component)]
struct CellBg(Pos);
#[derive(Component)]
struct CellUnit(Pos);
#[derive(Component)]
struct CellIntent(Pos);
#[derive(Component)]
struct CellHp(Pos);
#[derive(Component)]
struct CellGrade(Pos);

#[derive(Component)]
struct HandSlot(usize);
#[derive(Component)]
struct SlotIcon(usize);
#[derive(Component)]
struct SlotName(usize);
#[derive(Component)]
struct SlotText(usize);
#[derive(Component)]
struct SlotKey;

#[derive(Component)]
enum TopText {
    Hp,
    Block,
    Groove,
    Gold,
    Room,
}
#[derive(Component)]
struct GroovePip(u8);
#[derive(Component)]
struct BeatPip(u32);

#[derive(Component)]
struct SideStatus;
#[derive(Component)]
struct SideLog;
#[derive(Component)]
struct CountIn;
#[derive(Component)]
struct Banner;

fn spawn_hud(mut commands: Commands, art: Res<Art>) {
    commands.insert_resource(Feedback::default());
    commands
        .spawn((ui::screen(), DespawnOnExit(AppState::Run)))
        .with_children(|root| {
            top_bar(root);
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_grow: 1.0,
                column_gap: Val::Px(16.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|middle| {
                left_panel(middle);
                board(middle, &art);
                right_panel(middle);
            });
            hand(root, &art);
        });
}

fn top_bar(root: &mut ChildSpawnerCommands) {
    root.spawn(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        width: Val::Percent(100.0),
        height: Val::Px(56.0),
        padding: UiRect::horizontal(Val::Px(24.0)),
        ..default()
    })
    .insert(BackgroundColor(palette::PANEL))
    .with_children(|bar| {
        bar.spawn((ui::text("", 26.0, palette::HP), TopText::Hp));
        bar.spawn((ui::text("", 26.0, palette::BLOCK), TopText::Block));
        bar.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|g| {
            g.spawn((ui::text("", 26.0, palette::GROOVE), TopText::Groove));
            for i in 0..3 {
                g.spawn((
                    Node {
                        width: Val::Px(12.0),
                        height: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(palette::DIM),
                    GroovePip(i),
                ));
            }
        });
        bar.spawn((ui::text("", 26.0, palette::GOLD), TopText::Gold));
        bar.spawn((ui::text("", 20.0, palette::TEXT), TopText::Room));
        bar.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|pips| {
            for i in 0..BEATS_PER_MEASURE {
                pips.spawn((
                    Node {
                        width: Val::Px(if i == 0 { 30.0 } else { 22.0 }),
                        height: Val::Px(30.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(palette::DIM),
                    BorderColor::all(palette::DIM),
                    BeatPip(i),
                ));
            }
        });
    });
}

fn left_panel(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: Val::Px(290.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
        ))
        .with_children(|p| {
            p.spawn(ui::text("CONTROLS", 18.0, palette::GOLD));
            for line in [
                "1-4    select a card (free)",
                "Arrow  attack / move / play",
                "Space  skill, or rest",
                "Hold   charge cards: release",
                "       on the 3rd beat",
                "Esc    pause",
            ] {
                p.spawn(ui::text(line, 14.0, palette::TEXT));
            }
            p.spawn(ui::text("", 8.0, palette::TEXT));
            p.spawn(ui::text("ON THE BEAT", 18.0, palette::GOLD));
            for line in [
                "One action per beat.",
                "You act first, then enemies.",
                "Perfect: +bonus. Miss: lose",
                "the beat and a Groove tier.",
                "4 clean beats raise Groove.",
                "Losing HP resets it to x1.",
                "Icons above enemies show",
                "their next action.",
            ] {
                p.spawn(ui::text(line, 14.0, palette::TEXT));
            }
        });
}

fn board(parent: &mut ChildSpawnerCommands, art: &Art) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|grid| {
            for row in 0..SIZE {
                grid.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|r| {
                    for col in 0..SIZE {
                        let pos = Pos::from_coords(col, row).expect("on the board");
                        cell(r, pos, art);
                    }
                });
            }
            // Count-in and banners over the board.
            grid.spawn(Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|o| {
                o.spawn((ui::text("", 30.0, palette::GOLD), Banner));
                o.spawn((ui::text("", 120.0, palette::TEXT), CountIn));
            });
        });
}

fn cell(row: &mut ChildSpawnerCommands, pos: Pos, art: &Art) {
    row.spawn((
        Node {
            width: Val::Px(CELL),
            height: Val::Px(CELL),
            border: UiRect::all(Val::Px(2.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(palette::TILE),
        BorderColor::all(palette::TILE_EDGE),
        CellBg(pos),
    ))
    .with_children(|c| {
        c.spawn((
            Node {
                width: Val::Px(64.0),
                height: Val::Px(64.0),
                ..default()
            },
            ImageNode::new(art.player.clone()),
            Visibility::Hidden,
            CellUnit(pos),
        ));
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(2.0),
                right: Val::Px(2.0),
                width: Val::Px(30.0),
                height: Val::Px(30.0),
                padding: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            ImageNode::new(art.icon(Icon::Idle)),
            BackgroundColor(palette::INTENT),
            Visibility::Hidden,
            CellIntent(pos),
        ));
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(2.0),
                left: Val::Px(4.0),
                ..default()
            },
            ui::text("", 14.0, palette::TEXT),
            CellHp(pos),
        ));
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(2.0),
                left: Val::Px(4.0),
                ..default()
            },
            ui::text("", 15.0, palette::TEXT),
            CellGrade(pos),
        ));
    });
}

fn right_panel(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: Val::Px(270.0),
                height: Val::Px(476.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
        ))
        .with_children(|p| {
            p.spawn((ui::text("", 15.0, palette::TEXT), SideStatus));
            p.spawn(ui::text("LOG", 18.0, palette::GOLD));
            p.spawn((ui::text("", 14.0, palette::TEXT), SideLog));
        });
}

fn hand(root: &mut ChildSpawnerCommands, art: &Art) {
    root.spawn(Node {
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(14.0),
        padding: UiRect::vertical(Val::Px(8.0)),
        ..default()
    })
    .with_children(|h| {
        for i in 0..HAND_SLOTS {
            h.spawn((
                Node {
                    width: Val::Px(250.0),
                    height: Val::Px(104.0),
                    border: UiRect::all(Val::Px(3.0)),
                    padding: UiRect::all(Val::Px(8.0)),
                    column_gap: Val::Px(10.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::CARD),
                BorderColor::all(palette::DIM),
                HandSlot(i),
            ))
            .with_children(|card| {
                card.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(2.0),
                        right: Val::Px(6.0),
                        ..default()
                    },
                    ui::text(format!("{}", i + 1), 22.0, palette::GOLD),
                    SlotKey,
                ));
                card.spawn((
                    Node {
                        width: Val::Px(48.0),
                        height: Val::Px(48.0),
                        ..default()
                    },
                    ImageNode::new(art.icon(Icon::Strike)),
                    SlotIcon(i),
                ));
                card.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|t| {
                    t.spawn((ui::text("", 20.0, palette::TEXT), SlotName(i)));
                    t.spawn((ui::text("", 14.0, palette::TEXT), SlotText(i)));
                });
            });
        }
    });
}

// Feedback from resolved steps (beat-and-timing FR-014).

fn enemy_name(run: &RunState, room: usize, id: EnemyId) -> &'static str {
    run.room_at(room).enemies[id.0].kind.name()
}

fn collect_feedback(
    mut steps: MessageReader<RoomStep>,
    mut cleared: MessageReader<RoomCleared>,
    run: Res<RunState>,
    time: Res<Time<Real>>,
    mut feedback: ResMut<Feedback>,
) {
    let now = time.elapsed_secs_f64();
    for RoomStep {
        room,
        step,
        before,
        player_before,
    } in steps.read()
    {
        let events = match step {
            Step::Beat { input, events, .. } => {
                feedback.grade = Some(match input {
                    BeatInput::Act {
                        grade: Grade::Perfect,
                        ..
                    } => ("PERFECT", palette::GOLD, now),
                    BeatInput::Act {
                        grade: Grade::Good, ..
                    } => ("GOOD", palette::BLOCK, now),
                    BeatInput::Miss => ("MISS", palette::HP, now),
                    BeatInput::Hold => ("HOLD", palette::CHARGE, now),
                });
                events
            }
            Step::Between { events } => events,
        };
        let pos_of = |id: EnemyId| before.iter().find(|(e, _)| *e == id).map(|(_, p)| *p);
        for event in events {
            match event {
                CombatEvent::CardPlayed { card } => {
                    feedback.say(format!("You play {}.", card.name()))
                }
                CombatEvent::EnemyDamaged { enemy, amount } => {
                    if let Some(p) = pos_of(*enemy) {
                        feedback.flashes.push((p, now));
                    }
                    let name = enemy_name(&run, *room, *enemy);
                    feedback.say(format!("{name} takes {amount}."));
                }
                CombatEvent::EnemyDied { enemy } => {
                    let name = enemy_name(&run, *room, *enemy);
                    feedback.say(format!("{name} is destroyed!"));
                }
                CombatEvent::EnemyPushed { enemy, .. } => {
                    let name = enemy_name(&run, *room, *enemy);
                    feedback.say(format!("{name} is pushed back."));
                }
                CombatEvent::PlayerHit {
                    by,
                    amount,
                    absorbed,
                } => {
                    feedback.flashes.push((*player_before, now));
                    let name = enemy_name(&run, *room, *by);
                    if *absorbed > 0 {
                        feedback.say(format!("{name} hits for {amount} ({absorbed} blocked)."));
                    } else {
                        feedback.say(format!("{name} hits you for {amount}."));
                    }
                }
                CombatEvent::BlockGained { amount } => feedback.say(format!("+{amount} block.")),
                CombatEvent::ChargeStarted { .. } => {
                    feedback.say("Charging... keep holding!".to_string())
                }
                CombatEvent::ChargeLost => feedback.say("The charge is lost.".to_string()),
                CombatEvent::Reshuffled => feedback.say("Reshuffle!".to_string()),
                CombatEvent::Splat { .. } => feedback.say("SPLAT!".to_string()),
                CombatEvent::PlayerDefeated => feedback.say("You fall...".to_string()),
                CombatEvent::Rested
                | CombatEvent::PlayerMoved { .. }
                | CombatEvent::BlockExpired
                | CombatEvent::EnemyMoved { .. }
                | CombatEvent::Drew { .. }
                | CombatEvent::GrooveSettled { .. }
                | CombatEvent::RoomCleared { .. } => {}
            }
        }
    }
    for c in cleared.read() {
        feedback.say(format!("Room {} cleared! +{} gold", c.room + 1, c.gold));
    }
    feedback.flashes.retain(|(_, t)| now - t < FLASH_SECONDS);
}

// The board (combat FR-015, FR-016).

// A Bevy system reads one query per kind of cell child.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn draw_board(
    run: Res<RunState>,
    art: Res<Art>,
    feedback: Res<Feedback>,
    time: Res<Time<Real>>,
    mut cells: Query<(&CellBg, &mut BackgroundColor, &mut BorderColor), Without<CellIntent>>,
    mut units: Query<(&CellUnit, &mut ImageNode, &mut Visibility), Without<CellIntent>>,
    mut intents: Query<
        (
            &CellIntent,
            &mut ImageNode,
            &mut BackgroundColor,
            &mut Visibility,
        ),
        Without<CellUnit>,
    >,
    mut hps: Query<(&CellHp, &mut Text), Without<CellGrade>>,
    mut grades: Query<(&CellGrade, &mut Text, &mut TextColor), Without<CellHp>>,
) {
    let combat = run.combat();
    let player = combat.player().pos;
    let telegraphs = combat.telegraphs();
    let now = time.elapsed_secs_f64();

    // Highlighted tiles: the selected attack's reach, and any coming SPLAT.
    let mut reach: Vec<Pos> = Vec::new();
    if let Some(charge) = combat.charge() {
        reach = snare_tiles(player, charge.dir);
    } else if let Some(card) = combat.selected_card() {
        match card.kind() {
            CardKind::Attack => reach = Dir::ALL.iter().filter_map(|&d| player.step(d)).collect(),
            CardKind::Charge => {
                reach = Dir::ALL
                    .iter()
                    .flat_map(|&d| snare_tiles(player, d))
                    .collect()
            }
            CardKind::Skill | CardKind::Move => {}
        }
    }
    let splat: Vec<Pos> = telegraphs
        .iter()
        .filter(|t| t.intent == Intent::Splat)
        .filter_map(|t| combat.enemy(t.enemy))
        .flat_map(|e| splat_tiles(e.pos))
        .collect();

    for (cell, mut bg, mut border) in &mut cells {
        let (c, r) = cell.0.coords();
        let mut color = if (c + r) % 2 == 0 {
            palette::TILE
        } else {
            palette::TILE_ALT
        };
        if reach.contains(&cell.0) {
            color = if combat.charge().is_some() {
                palette::CHARGE_TILE
            } else {
                palette::REACH
            };
        }
        if splat.contains(&cell.0) {
            color = palette::SPLAT_TILE;
        }
        if feedback.flashes.iter().any(|(p, _)| *p == cell.0) {
            color = palette::FLASH;
        }
        bg.0 = color;
        *border = BorderColor::all(if cell.0 == player {
            palette::GOLD
        } else {
            palette::TILE_EDGE
        });
    }

    for (unit, mut image, mut vis) in &mut units {
        if unit.0 == player {
            image.image = art.player.clone();
            *vis = Visibility::Inherited;
        } else if let Some(e) = combat.enemies().iter().find(|e| e.pos == unit.0) {
            image.image = art.enemy(&e.kind);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for (cell, mut image, mut bg, mut vis) in &mut intents {
        let telegraph = combat
            .enemies()
            .iter()
            .find(|e| e.pos == cell.0)
            .and_then(|e| telegraphs.iter().find(|t| t.enemy == e.id));
        match telegraph {
            Some(t) => {
                image.image = art.icon(Icon::for_intent(t.intent));
                bg.0 = if t.warning {
                    palette::WARNING
                } else {
                    palette::INTENT
                };
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }

    for (cell, mut text) in &mut hps {
        text.0 = match combat.enemies().iter().find(|e| e.pos == cell.0) {
            Some(e) => format!("{}/{}", e.hp, e.kind.max_hp()),
            None if cell.0 == player && combat.player().block > 0 => {
                format!("+{}", combat.player().block)
            }
            None => String::new(),
        };
    }

    for (cell, mut text, mut color) in &mut grades {
        match feedback.grade {
            Some((label, c, at)) if cell.0 == player && now - at < GRADE_SECONDS => {
                text.0 = label.to_string();
                color.0 = c;
            }
            _ => text.0.clear(),
        }
    }
}

// The hand (combat FR-016, drummer-starter-deck FR-005).

#[allow(clippy::type_complexity)]
fn draw_hand(
    run: Res<RunState>,
    art: Res<Art>,
    mut slots: Query<(&HandSlot, &mut BorderColor, &mut BackgroundColor)>,
    mut icons: Query<(&SlotIcon, &mut ImageNode, &mut Visibility)>,
    mut names: Query<(&SlotName, &mut Text, &mut TextColor), Without<SlotText>>,
    mut texts: Query<(&SlotText, &mut Text, &mut TextColor), Without<SlotName>>,
) {
    let combat = run.combat();
    let hand = combat.hand();
    let charge = combat.charge();
    let playable = |slot: usize| {
        !combat.reshuffle_next() && charge.is_none_or(|c| c.slot == slot) && hand[slot].is_some()
    };
    for (slot, mut border, mut bg) in &mut slots {
        let i = slot.0;
        *border = BorderColor::all(if charge.is_some_and(|c| c.slot == i) {
            palette::CHARGE
        } else if combat.selected() == Some(i) {
            palette::GOLD
        } else {
            palette::DIM
        });
        bg.0 = if playable(i) {
            palette::CARD
        } else {
            palette::CARD_DIM
        };
    }
    for (slot, mut image, mut vis) in &mut icons {
        match hand[slot.0] {
            Some(card) => {
                image.image = art.icon(Icon::for_card(card));
                image.color = Color::WHITE.with_alpha(if playable(slot.0) { 1.0 } else { 0.35 });
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
    for (slot, mut text, mut color) in &mut names {
        text.0 = hand[slot.0].map_or("(empty)", Card::name).to_string();
        color.0 = fade(palette::TEXT, playable(slot.0));
    }
    for (slot, mut text, mut color) in &mut texts {
        text.0 = hand[slot.0].map_or("", Card::text).to_string();
        color.0 = fade(palette::SUBTLE, playable(slot.0));
    }
}

fn fade(color: Color, on: bool) -> Color {
    if on { color } else { color.with_alpha(0.35) }
}

// The top bar (demo FR-009, beat-and-timing FR-013).

#[allow(clippy::type_complexity)]
fn draw_top_bar(
    run: Res<RunState>,
    conductor: Res<Conductor>,
    settings: Res<Settings>,
    mut texts: Query<(&TopText, &mut Text)>,
    mut groove_pips: Query<(&GroovePip, &mut BackgroundColor), Without<BeatPip>>,
    mut beat_pips: Query<(&BeatPip, &mut BackgroundColor, &mut BorderColor), Without<GroovePip>>,
) {
    let combat = run.combat();
    let groove = combat.groove();
    for (which, mut text) in &mut texts {
        text.0 = match which {
            TopText::Hp => format!("HP {}/{}", combat.player().hp, PLAYER_MAX_HP),
            TopText::Block => format!("Block {}", combat.player().block),
            TopText::Groove => format!("Groove x{}", groove.tier()),
            TopText::Gold => format!("Gold {}", run.gold),
            TopText::Room => run.current_room().name.to_string(),
        };
    }
    for (pip, mut bg) in &mut groove_pips {
        bg.0 = if pip.0 < groove.streak() {
            palette::GROOVE
        } else {
            palette::DIM
        };
    }

    let visual = settings.visual_time(&conductor);
    let beat = (visual / BEAT_SECONDS).floor();
    let since = visual - beat * BEAT_SECONDS;
    let current = (beat as i64).rem_euclid(i64::from(BEATS_PER_MEASURE)) as u32;
    let started = visual >= 0.0 && !conductor.is_paused();
    for (pip, mut bg, mut border) in &mut beat_pips {
        let lit = if pip.0 == 0 {
            palette::GOLD
        } else {
            palette::BLOCK
        };
        if started && pip.0 == current {
            let pulse = (1.0 - since / 0.2).clamp(0.0, 1.0) as f32;
            bg.0 = lit.mix(&palette::DIM, 1.0 - (0.4 + 0.6 * pulse));
            *border = BorderColor::all(lit);
        } else {
            bg.0 = palette::DIM;
            *border = BorderColor::all(if pip.0 == 0 {
                palette::GOLD.with_alpha(0.4)
            } else {
                palette::DIM
            });
        }
    }
}

fn draw_side(
    run: Res<RunState>,
    feedback: Res<Feedback>,
    mut status: Query<&mut Text, (With<SideStatus>, Without<SideLog>)>,
    mut log: Query<&mut Text, (With<SideLog>, Without<SideStatus>)>,
) {
    let combat = run.combat();
    let mut lines = vec![format!(
        "Draw {}   Discard {}",
        combat.draw_pile(),
        combat.discard_pile()
    )];
    if combat.reshuffle_next() {
        lines.push("Next beat: RESHUFFLE".into());
        lines.push("  (move or rest only)".into());
    }
    if let Some(charge) = combat.charge() {
        lines.push(format!("Charging! Release on beat {}", charge.start + 2));
    }
    if let Some(fill) = combat.fill_bonus() {
        lines.push(format!("Fill: next attack +{fill}"));
    }
    match combat.selected_card() {
        Some(card) => lines.push(format!("Selected: {}", card.name())),
        None => lines.push("Selected: nothing".into()),
    }
    if let Ok(mut text) = status.single_mut() {
        text.0 = lines.join("\n");
    }
    if let Ok(mut text) = log.single_mut() {
        text.0 = feedback.log.iter().cloned().collect::<Vec<_>>().join("\n");
    }
}

fn draw_overlay(
    run: Res<RunState>,
    conductor: Res<Conductor>,
    settings: Res<Settings>,
    mut count: Query<&mut Text, (With<CountIn>, Without<Banner>)>,
    mut banner: Query<&mut Text, (With<Banner>, Without<CountIn>)>,
) {
    let visual = settings.visual_time(&conductor);
    let input = settings.input_time(&conductor);
    let number = run.encounter.count_in_number(visual);
    if let Ok(mut text) = count.single_mut() {
        text.0 = if run.paused {
            String::new()
        } else {
            number.map(|n| n.to_string()).unwrap_or_default()
        };
    }
    if let Ok(mut text) = banner.single_mut() {
        text.0 = if run.paused {
            "PAUSED - Esc to resume".to_string()
        } else if run.encounter.in_count_in(input) {
            run.current_room().name.to_string()
        } else {
            String::new()
        };
    }
}
