//! The in-room screen: the enemy row with telegraphs, the player, the hand,
//! the HUD and feedback (demo FR-009, FR-010; combat FR-015, FR-016;
//! beat-and-timing FR-013, FR-014).

use std::collections::VecDeque;

use bevy::prelude::*;
use crypt_core::card::Card;
use crypt_core::combat::{BeatInput, CombatEvent, Grade, HAND_SLOTS};
use crypt_core::content::{BEAT_SECONDS, BEATS_PER_MEASURE, MAX_ENEMIES, PLAYER_MAX_HP};
use crypt_core::encounter::Step;
use crypt_core::enemy::{EnemyId, Intent, Telegraph};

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
                    draw_enemies,
                    draw_player,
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

const PANEL_WIDTH: f32 = 196.0;
const SPRITE: f32 = 120.0;
const GRADE_SECONDS: f64 = 0.45;
const FLASH_SECONDS: f64 = 0.18;
const LOG_LINES: usize = 12;

#[derive(Resource, Default)]
struct Feedback {
    /// Label, colour and real time of the last graded beat.
    grade: Option<(&'static str, Color, f64)>,
    enemy_flashes: Vec<(EnemyId, f64)>,
    player_flash: Option<f64>,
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

/// The parts of the enemy panel at a place in the row, left to right.
#[derive(Component)]
struct EnemyPanel(usize);
#[derive(Component)]
struct EnemySprite(usize);
#[derive(Component)]
struct IntentBox(usize);
#[derive(Component)]
struct IntentIcon(usize);
#[derive(Component)]
struct IntentText(usize);
#[derive(Component)]
struct EnemyName(usize);
#[derive(Component)]
struct EnemyHp(usize);
#[derive(Component)]
struct EnemyState(usize);
#[derive(Component)]
struct TargetMark(usize);

#[derive(Component)]
struct PlayerSprite;
#[derive(Component)]
struct PlayerGrade;
#[derive(Component)]
struct PlayerDefence;

#[derive(Component)]
struct HandSlot(usize);
#[derive(Component)]
struct SlotIcon(usize);
#[derive(Component)]
struct SlotName(usize);
#[derive(Component)]
struct SlotText(usize);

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
/// The backdrop behind the count-in and banners, shown only with them.
#[derive(Component)]
struct Overlay;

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
                arena(middle, &art);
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
                width: Val::Px(270.0),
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
                "1-4    play, on the beat",
                "Space  rest",
                "<- ->  choose target (free)",
                "Snare  hold its key, release",
                "       on the 3rd beat",
                "Esc    pause",
            ] {
                p.spawn(ui::text(line, 14.0, palette::TEXT));
            }
            p.spawn(ui::text("", 8.0, palette::TEXT));
            p.spawn(ui::text("ON THE BEAT", 18.0, palette::GOLD));
            for line in [
                "One card per beat. Your",
                "card lands, then enemies act.",
                "Perfect: +bonus. Miss: lose",
                "the beat and a Groove tier.",
                "4 clean beats raise Groove.",
                "Losing HP resets it to x1.",
                "Block and evade last until",
                "the end of the measure.",
            ] {
                p.spawn(ui::text(line, 14.0, palette::TEXT));
            }
        });
}

/// The enemy row, the count-in over it, and the player below it.
fn arena(parent: &mut ChildSpawnerCommands, art: &Art) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|a| {
            a.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|row| {
                for i in 0..MAX_ENEMIES {
                    enemy_panel(row, i, art);
                }
                // Count-in and banners over the row.
                row.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Overlay,
                ))
                .with_children(|o| {
                    o.spawn((ui::text("", 30.0, palette::GOLD), Banner));
                    o.spawn((ui::text("", 120.0, palette::TEXT), CountIn));
                });
            });
            player_line(a, art);
        });
}

fn enemy_panel(row: &mut ChildSpawnerCommands, i: usize, art: &Art) {
    row.spawn((
        Node {
            width: Val::Px(PANEL_WIDTH),
            height: Val::Px(330.0),
            border: UiRect::all(Val::Px(3.0)),
            padding: UiRect::all(Val::Px(8.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            ..default()
        },
        BackgroundColor(palette::TILE),
        BorderColor::all(palette::TILE_EDGE),
        Visibility::Hidden,
        EnemyPanel(i),
    ))
    .with_children(|p| {
        p.spawn((ui::text("", 15.0, palette::GOLD), TargetMark(i)));
        // The telegraph: what it does next, and when it next hits.
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(palette::INTENT),
            IntentBox(i),
        ))
        .with_children(|t| {
            t.spawn((
                Node {
                    width: Val::Px(32.0),
                    height: Val::Px(32.0),
                    ..default()
                },
                ImageNode::new(art.icon(Icon::Idle)),
                IntentIcon(i),
            ));
            t.spawn((ui::text("", 14.0, palette::TEXT), IntentText(i)));
        });
        p.spawn((
            Node {
                width: Val::Px(SPRITE),
                height: Val::Px(SPRITE),
                margin: UiRect::vertical(Val::Px(6.0)),
                ..default()
            },
            ImageNode::new(art.bat.clone()),
            EnemySprite(i),
        ));
        p.spawn((ui::text("", 20.0, palette::TEXT), EnemyName(i)));
        p.spawn((ui::text("", 18.0, palette::HP), EnemyHp(i)));
        p.spawn((ui::text("", 15.0, palette::SUBTLE), EnemyState(i)));
    });
}

fn player_line(parent: &mut ChildSpawnerCommands, art: &Art) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(16.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
            BorderColor::all(palette::TILE_EDGE),
            PlayerSprite,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Px(64.0),
                    height: Val::Px(64.0),
                    ..default()
                },
                ImageNode::new(art.player.clone()),
            ));
            p.spawn((ui::text("", 18.0, palette::BLOCK), PlayerDefence));
            p.spawn((
                Node {
                    width: Val::Px(130.0),
                    ..default()
                },
                ui::text("", 28.0, palette::TEXT),
                PlayerGrade,
            ));
        });
}

fn right_panel(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: Val::Px(250.0),
                height: Val::Px(440.0),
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

fn intent_name(intent: Intent) -> &'static str {
    match intent {
        Intent::Fly => "Fly",
        Intent::Swoop => "Swoop",
        Intent::Perch => "Perch",
        Intent::Rattle => "Rattle",
        Intent::Raise => "Raise",
        Intent::Strike => "Strike",
        Intent::Idle => "Idle",
        Intent::WindUp => "Wind-up",
        Intent::Splat => "SPLAT",
    }
}

fn collect_feedback(
    mut steps: MessageReader<RoomStep>,
    mut cleared: MessageReader<RoomCleared>,
    run: Res<RunState>,
    time: Res<Time<Real>>,
    mut feedback: ResMut<Feedback>,
) {
    let now = time.elapsed_secs_f64();
    for RoomStep { room, step } in steps.read() {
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
        for event in events {
            let name = |id: &EnemyId| enemy_name(&run, *room, *id);
            let line = match event {
                CombatEvent::CardPlayed { card } => format!("You play {}.", card.name()),
                CombatEvent::AttackMissed { enemy } => {
                    format!("{} is airborne: miss!", name(enemy))
                }
                CombatEvent::EnemyDamaged { enemy, amount } => {
                    feedback.enemy_flashes.push((*enemy, now));
                    format!("{} takes {amount}.", name(enemy))
                }
                CombatEvent::EnemyStaggered { enemy } => format!("{} is staggered!", name(enemy)),
                CombatEvent::EnemyDied { enemy } => format!("{} is destroyed!", name(enemy)),
                CombatEvent::EnemyActed {
                    enemy,
                    intent: intent @ (Intent::Swoop | Intent::Splat),
                } => format!("{}: {}!", name(enemy), intent_name(*intent)),
                CombatEvent::PlayerHit {
                    by,
                    amount,
                    absorbed,
                    evaded,
                } => {
                    if *evaded {
                        format!("You evade {}'s {amount}.", name(by))
                    } else {
                        if absorbed < amount {
                            feedback.player_flash = Some(now);
                        }
                        if *absorbed > 0 {
                            format!("{} hits for {amount} ({absorbed} blocked).", name(by))
                        } else {
                            format!("{} hits you for {amount}.", name(by))
                        }
                    }
                }
                CombatEvent::BlockGained { amount } => format!("+{amount} block."),
                CombatEvent::EvadeGained => "You'll evade the next hit.".to_string(),
                CombatEvent::ChargeStarted => "Charging... keep holding!".to_string(),
                CombatEvent::ChargeLost => "The charge is lost.".to_string(),
                CombatEvent::Reshuffled => "Reshuffle!".to_string(),
                CombatEvent::PlayerDefeated => "You fall...".to_string(),
                CombatEvent::Rested
                | CombatEvent::DefenceExpired
                | CombatEvent::EnemyActed { .. }
                | CombatEvent::Drew { .. }
                | CombatEvent::GrooveSettled { .. }
                | CombatEvent::RoomCleared { .. } => continue,
            };
            feedback.say(line);
        }
    }
    for c in cleared.read() {
        feedback.say(format!("Room {} cleared! +{} gold", c.room + 1, c.gold));
    }
    feedback
        .enemy_flashes
        .retain(|(_, t)| now - t < FLASH_SECONDS);
    if feedback
        .player_flash
        .is_some_and(|t| now - t >= FLASH_SECONDS)
    {
        feedback.player_flash = None;
    }
}

// The enemy row (combat FR-001, FR-005, FR-015, FR-016).

/// The telegraph's text: the next step, and when the next hit lands.
fn telegraph_text(t: &Telegraph) -> String {
    let next = match t.intent {
        None => "Staggered".to_string(),
        Some(intent) => match intent.damage() {
            Some(d) => format!("{} {d}", intent_name(intent)),
            None => intent_name(intent).to_string(),
        },
    };
    match t.next_damage {
        Some((beats, damage)) if beats > 1 => format!("{next}\nhits {damage} in {beats}"),
        _ => next,
    }
}

// A Bevy system reads one query per kind of panel child.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn draw_enemies(
    run: Res<RunState>,
    art: Res<Art>,
    feedback: Res<Feedback>,
    mut panels: Query<(
        &EnemyPanel,
        &mut Visibility,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut sprites: Query<(&EnemySprite, &mut ImageNode), Without<IntentIcon>>,
    mut boxes: Query<(&IntentBox, &mut BackgroundColor), Without<EnemyPanel>>,
    mut icons: Query<(&IntentIcon, &mut ImageNode), Without<EnemySprite>>,
    mut texts: ParamSet<(
        Query<(&IntentText, &mut Text)>,
        Query<(&EnemyName, &mut Text)>,
        Query<(&EnemyHp, &mut Text)>,
        Query<(&EnemyState, &mut Text)>,
        Query<(&TargetMark, &mut Text)>,
    )>,
) {
    let combat = run.combat();
    let enemies = combat.enemies();
    let telegraphs = combat.telegraphs();
    let target = combat.target();

    for (panel, mut vis, mut bg, mut border) in &mut panels {
        let Some(e) = enemies.get(panel.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = Visibility::Inherited;
        let flashing = feedback.enemy_flashes.iter().any(|(id, _)| *id == e.id);
        bg.0 = if flashing {
            palette::FLASH
        } else {
            palette::TILE
        };
        *border = BorderColor::all(if target == Some(e.id) {
            palette::GOLD
        } else {
            palette::TILE_EDGE
        });
    }
    for (sprite, mut image) in &mut sprites {
        if let Some(e) = enemies.get(sprite.0) {
            image.image = art.enemy(e.kind);
            // An airborne Bat is drawn faded: attacks pass through it.
            image.color = Color::WHITE.with_alpha(if e.airborne { 0.55 } else { 1.0 });
        }
    }
    for (b, mut bg) in &mut boxes {
        if let Some(t) = telegraphs.get(b.0) {
            bg.0 = if t.warning {
                palette::WARNING
            } else {
                palette::INTENT
            };
        }
    }
    for (icon, mut image) in &mut icons {
        if let Some(t) = telegraphs.get(icon.0) {
            image.image = art.icon(t.intent.map_or(Icon::Stagger, Icon::for_intent));
        }
    }
    for (i, mut text) in &mut texts.p0() {
        if let Some(t) = telegraphs.get(i.0) {
            text.0 = telegraph_text(t);
        }
    }
    for (n, mut text) in &mut texts.p1() {
        if let Some(e) = enemies.get(n.0) {
            text.0 = e.kind.name().to_string();
        }
    }
    for (h, mut text) in &mut texts.p2() {
        if let Some(e) = enemies.get(h.0) {
            text.0 = format!("HP {}/{}", e.hp, e.kind.max_hp());
        }
    }
    for (s, mut text) in &mut texts.p3() {
        if let Some(e) = enemies.get(s.0) {
            text.0 = if e.staggered {
                "STAGGERED".to_string()
            } else if e.airborne {
                "AIRBORNE - attacks miss".to_string()
            } else {
                String::new()
            };
        }
    }
    for (m, mut text) in &mut texts.p4() {
        let targeted = enemies.get(m.0).is_some_and(|e| target == Some(e.id));
        text.0 = if targeted { "TARGET" } else { "" }.to_string();
    }
}

// The player (combat FR-016, beat-and-timing FR-014).

#[allow(clippy::type_complexity)]
fn draw_player(
    run: Res<RunState>,
    feedback: Res<Feedback>,
    time: Res<Time<Real>>,
    mut line: Query<&mut BackgroundColor, With<PlayerSprite>>,
    mut defence: Query<&mut Text, (With<PlayerDefence>, Without<PlayerGrade>)>,
    mut grade: Query<(&mut Text, &mut TextColor), (With<PlayerGrade>, Without<PlayerDefence>)>,
) {
    let player = run.combat().player();
    let now = time.elapsed_secs_f64();
    if let Ok(mut bg) = line.single_mut() {
        bg.0 = if feedback.player_flash.is_some() {
            palette::FLASH
        } else {
            palette::PANEL
        };
    }
    if let Ok(mut text) = defence.single_mut() {
        let mut parts = vec![format!("HP {}", player.hp)];
        if player.block > 0 {
            parts.push(format!("Block {}", player.block));
        }
        if player.evade {
            parts.push("EVADE".to_string());
        }
        text.0 = parts.join("   ");
    }
    if let Ok((mut text, mut color)) = grade.single_mut() {
        match feedback.grade {
            Some((label, c, at)) if now - at < GRADE_SECONDS => {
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
    let player = combat.player();
    for (which, mut text) in &mut texts {
        text.0 = match which {
            TopText::Hp => format!("HP {}/{}", player.hp, PLAYER_MAX_HP),
            TopText::Block => {
                if player.evade {
                    format!("Block {}  Evade", player.block)
                } else {
                    format!("Block {}", player.block)
                }
            }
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
        lines.push("  (no cards: rest only)".into());
    }
    if let Some(charge) = combat.charge() {
        lines.push(format!("Charging! Release on beat {}", charge.start + 2));
    }
    if let Some(fill) = combat.fill_bonus() {
        lines.push(format!("Fill: next attack +{fill}"));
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
    mut overlay: Query<&mut BackgroundColor, With<Overlay>>,
) {
    let visual = settings.visual_time(&conductor);
    let input = settings.input_time(&conductor);
    let number = run.encounter.count_in_number(visual);
    let shown = run.paused || run.encounter.in_count_in(input);
    if let Ok(mut bg) = overlay.single_mut() {
        bg.0 = if shown {
            palette::BACKGROUND.with_alpha(0.8)
        } else {
            Color::NONE
        };
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crypt_core::enemy::EnemyId;

    fn telegraph(intent: Option<Intent>, next_damage: Option<(u32, u32)>) -> Telegraph {
        Telegraph {
            enemy: EnemyId(0),
            intent,
            next_damage,
            airborne: false,
            staggered: intent.is_none(),
            warning: false,
        }
    }

    #[test]
    fn telegraphs_say_what_comes_next_and_when_it_hits() {
        assert_eq!(
            telegraph_text(&telegraph(Some(Intent::Strike), Some((1, 5)))),
            "Strike 5"
        );
        assert_eq!(
            telegraph_text(&telegraph(Some(Intent::Rattle), Some((3, 5)))),
            "Rattle\nhits 5 in 3"
        );
        assert_eq!(
            telegraph_text(&telegraph(None, Some((2, 5)))),
            "Staggered\nhits 5 in 2"
        );
        assert_eq!(telegraph_text(&telegraph(Some(Intent::Idle), None)), "Idle");
    }
}
