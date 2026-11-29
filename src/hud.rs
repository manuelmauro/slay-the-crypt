//! The in-room screen: the enemy row, the timeline, the player, the hand,
//! the HUD and feedback (demo FR-009, FR-010; combat FR-021, FR-022;
//! beat-and-timing FR-013..FR-015).

use std::collections::VecDeque;

use bevy::prelude::*;
use crypt_core::card::Card;
use crypt_core::combat::{
    Combat, CombatEvent, DOWNBEATS, FINISHER_SLOT, Grade, NoteState, Outcome, Play, SLOTS,
    Targeting,
};
use crypt_core::content::{BEATS_PER_MEASURE, MAX_ENEMIES, PLAYER_MAX_HP};
use crypt_core::encounter::{Encounter, Step};
use crypt_core::enemy::{EnemyId, Move};
use crypt_core::timing::WINDOW;

use crate::art::{Art, Icon};
use crate::conductor::{Conductor, Settings};
use crate::run::{AppState, CARD_KEY_NAMES, RoomCleared, RoomStep, RunState};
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
                    draw_timeline,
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

const ENEMY_WIDTH: f32 = 206.0;
const CELL_WIDTH: f32 = 74.0;
const FLASH_SECONDS: f64 = 0.18;
const LOG_LINES: usize = 14;

#[derive(Resource, Default)]
struct Feedback {
    enemy_flashes: Vec<(EnemyId, f64)>,
    player_flash: Option<f64>,
    /// Hand places whose card just fired.
    card_flashes: Vec<(usize, f64)>,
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
struct EnemyText(usize);

/// The parts of the timeline cell for a slot, 1 to 8.
#[derive(Component)]
struct Cell(u8);
#[derive(Component)]
struct CellIcon(u8);
#[derive(Component)]
struct CellText(u8);
/// The approach fill of a slot (beat-and-timing FR-015).
#[derive(Component)]
struct CellFill(u8);
/// The key that plays a slot.
#[derive(Component)]
struct CellKey(u8);
/// The line sweeping across the timeline.
#[derive(Component)]
struct Playhead;
/// Preview or execution, with the bar and beat.
#[derive(Component)]
struct PhaseLine;

/// Distance between the left edges of neighbouring timeline cells.
const CELL_PITCH: f32 = CELL_WIDTH + 6.0;

#[derive(Component)]
struct PlayerLine;
#[derive(Component)]
struct PlayerText;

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
struct BeatPip(u32);

#[derive(Component)]
struct SideStatus;
#[derive(Component)]
struct SideLog;
#[derive(Component)]
struct Banner;
/// The backdrop behind the banners, shown only with them.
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
                column_gap: Val::Px(14.0),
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
        height: Val::Px(52.0),
        padding: UiRect::horizontal(Val::Px(24.0)),
        ..default()
    })
    .insert(BackgroundColor(palette::PANEL))
    .with_children(|bar| {
        bar.spawn((ui::text("", 24.0, palette::HP), TopText::Hp));
        bar.spawn((ui::text("", 24.0, palette::BLOCK), TopText::Block));
        bar.spawn((ui::text("", 24.0, palette::GROOVE), TopText::Groove));
        bar.spawn((ui::text("", 24.0, palette::GOLD), TopText::Gold));
        bar.spawn((ui::text("", 18.0, palette::TEXT), TopText::Room));
        bar.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|pips| {
            for i in 0..BEATS_PER_MEASURE {
                pips.spawn((
                    Node {
                        width: Val::Px(if i == 0 { 28.0 } else { 20.0 }),
                        height: Val::Px(28.0),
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
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
        ))
        .with_children(|p| {
            p.spawn(ui::text("PREVIEW", 17.0, palette::GOLD));
            for line in ["Two bars: watch the enemy", "attacks and the open slots."] {
                p.spawn(ui::text(line, 13.0, palette::TEXT));
            }
            p.spawn(ui::text("EXECUTION", 17.0, palette::GOLD));
            for line in [
                "D F J K  fire that card on",
                "         an open slot",
                "Space    parry an attack",
                "Tab      focus an enemy",
                "Esc      pause",
            ] {
                p.spawn(ui::text(line, 13.0, palette::TEXT));
            }
            p.spawn(ui::text("RULES", 17.0, palette::GOLD));
            for line in [
                "Cards are reusable: one",
                "per open slot. Off the",
                "beat, nothing fires.",
                "Perfect parry: no damage,",
                "counter 2. Good: half.",
                "Slot 8 of a clean round:",
                "+3 finisher.",
                "Clean round: Groove +1,",
                "+1 attack damage per tier.",
            ] {
                p.spawn(ui::text(line, 13.0, palette::TEXT));
            }
        });
}

/// The enemy row, the timeline with banners over both, and the player.
fn arena(parent: &mut ChildSpawnerCommands, art: &Art) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|a| {
            a.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|stage| {
                stage
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for i in 0..MAX_ENEMIES {
                            enemy_panel(row, i, art);
                        }
                    });
                stage.spawn((ui::text("", 20.0, palette::GOLD), PhaseLine));
                timeline(stage, art);
                stage
                    .spawn((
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
                    });
            });
            player_line(a, art);
        });
}

fn enemy_panel(row: &mut ChildSpawnerCommands, i: usize, art: &Art) {
    row.spawn((
        Node {
            width: Val::Px(ENEMY_WIDTH),
            height: Val::Px(178.0),
            border: UiRect::all(Val::Px(3.0)),
            padding: UiRect::all(Val::Px(6.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(4.0),
            ..default()
        },
        BackgroundColor(palette::TILE),
        BorderColor::all(palette::TILE_EDGE),
        Visibility::Hidden,
        EnemyPanel(i),
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                width: Val::Px(72.0),
                height: Val::Px(72.0),
                ..default()
            },
            ImageNode::new(art.bat.clone()),
            EnemySprite(i),
        ));
        p.spawn((ui::text("", 14.0, palette::TEXT), EnemyText(i)));
    });
}

fn timeline(parent: &mut ChildSpawnerCommands, art: &Art) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(CELL_PITCH - CELL_WIDTH),
            ..default()
        })
        .with_children(|row| {
            for slot in 1..=SLOTS {
                row.spawn((
                    Node {
                        width: Val::Px(CELL_WIDTH),
                        height: Val::Px(112.0),
                        border: UiRect::all(Val::Px(3.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::vertical(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(palette::TILE),
                    BorderColor::all(palette::TILE_EDGE),
                    Cell(slot),
                ))
                .with_children(|c| {
                    // Drawn first, so behind everything else in the cell.
                    c.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            height: Val::Percent(0.0),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        CellFill(slot),
                    ));
                    c.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(2.0),
                            right: Val::Px(5.0),
                            ..default()
                        },
                        ui::text("", 13.0, palette::GOLD),
                        CellKey(slot),
                    ));
                    let beat = (slot - 1) % BEATS_PER_MEASURE as u8 + 1;
                    let color = if DOWNBEATS.contains(&slot) {
                        palette::GOLD
                    } else {
                        palette::SUBTLE
                    };
                    c.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(2.0),
                            left: Val::Px(5.0),
                            ..default()
                        },
                        ui::text(beat.to_string(), 14.0, color),
                    ));
                    // Keeps the icon and text below the top labels.
                    c.spawn(Node {
                        height: Val::Px(14.0),
                        ..default()
                    });
                    c.spawn((
                        Node {
                            width: Val::Px(36.0),
                            height: Val::Px(36.0),
                            ..default()
                        },
                        ImageNode::new(art.icon(Icon::Strike)),
                        Visibility::Hidden,
                        CellIcon(slot),
                    ));
                    c.spawn((ui::text("", 12.0, palette::TEXT), CellText(slot)));
                });
            }
            row.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(-6.0),
                    width: Val::Px(4.0),
                    height: Val::Px(124.0),
                    ..default()
                },
                BackgroundColor(palette::TEXT),
                Visibility::Hidden,
                Playhead,
            ));
        });
}

fn player_line(parent: &mut ChildSpawnerCommands, art: &Art) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
            BorderColor::all(palette::TILE_EDGE),
            PlayerLine,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Px(48.0),
                    height: Val::Px(48.0),
                    ..default()
                },
                ImageNode::new(art.player.clone()),
            ));
            p.spawn((ui::text("", 18.0, palette::BLOCK), PlayerText));
        });
}

fn right_panel(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: Val::Px(250.0),
                height: Val::Px(440.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
        ))
        .with_children(|p| {
            p.spawn((ui::text("", 14.0, palette::TEXT), SideStatus));
            p.spawn(ui::text("LOG", 17.0, palette::GOLD));
            p.spawn((ui::text("", 13.0, palette::TEXT), SideLog));
        });
}

fn hand(root: &mut ChildSpawnerCommands, art: &Art) {
    root.spawn(Node {
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(12.0),
        padding: UiRect::vertical(Val::Px(8.0)),
        ..default()
    })
    .with_children(|h| {
        for (i, (key, color)) in CARD_KEY_NAMES.iter().zip(palette::KEYS).enumerate() {
            h.spawn((
                Node {
                    width: Val::Px(270.0),
                    height: Val::Px(96.0),
                    border: UiRect::all(Val::Px(3.0)),
                    padding: UiRect::all(Val::Px(6.0)),
                    column_gap: Val::Px(10.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::CARD),
                BorderColor::all(color),
                HandSlot(i),
            ))
            .with_children(|card| {
                // combat FR-022: the key, large, in its own colour.
                card.spawn((
                    Node {
                        width: Val::Px(52.0),
                        height: Val::Px(52.0),
                        border: UiRect::all(Val::Px(3.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(color),
                    BackgroundColor(palette::PANEL),
                ))
                .with_children(|k| {
                    k.spawn(ui::text(*key, 34.0, color));
                });
                card.spawn((
                    Node {
                        width: Val::Px(40.0),
                        height: Val::Px(40.0),
                        ..default()
                    },
                    ImageNode::new(art.icon(Icon::Strike)),
                    SlotIcon(i),
                ));
                card.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|t| {
                    t.spawn((ui::text("", 18.0, palette::TEXT), SlotName(i)));
                    t.spawn((ui::text("", 13.0, palette::SUBTLE), SlotText(i)));
                });
            });
        }
    });
}

// Feedback from resolved steps.

fn enemy_name(run: &RunState, room: usize, id: EnemyId) -> &'static str {
    run.room_at(room).enemies[id.0].kind.name()
}

fn grade_name(grade: Grade) -> &'static str {
    match grade {
        Grade::Perfect => "Perfect",
        Grade::Good => "Good",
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
            Step::Slot { events, .. } | Step::RoundEnd { events } => events,
            Step::Revealed { .. } => continue,
        };
        if let Step::Slot { slot, .. } = step
            && let Some(Play::Fired { place, .. }) = run.combat().play_at(*slot)
            && *room == run.room
        {
            feedback.card_flashes.push((place, now));
        }
        for event in events {
            let name = |id: &EnemyId| enemy_name(&run, *room, *id);
            let line = match event {
                CombatEvent::RoundBegan { round } => format!("-- Round {round} --"),
                CombatEvent::CardFired { card, grade, slot } => {
                    format!("{} on {slot} ({}).", card.name(), grade_name(*grade))
                }
                CombatEvent::SlotMissed { slot } => format!("Off the beat on {slot}."),
                CombatEvent::Finisher { card } => format!("FINISHER! {} +3", card.name()),
                CombatEvent::AttackMissed { enemy } => {
                    format!("{} is airborne: miss!", name(enemy))
                }
                CombatEvent::EnemyDamaged { enemy, amount } => {
                    feedback.enemy_flashes.push((*enemy, now));
                    format!("{} takes {amount}.", name(enemy))
                }
                CombatEvent::EnemyStaggered { enemy } => format!("{} is staggered!", name(enemy)),
                CombatEvent::NoteRemoved { enemy } => {
                    format!("{}'s attack is knocked off.", name(enemy))
                }
                CombatEvent::EnemyDied { enemy } => format!("{} is destroyed!", name(enemy)),
                CombatEvent::Parried { enemy, grade } => {
                    let g = if *grade == Grade::Perfect {
                        "Perfect parry!"
                    } else {
                        "Parried."
                    };
                    format!("{g} ({})", name(enemy))
                }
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
                            format!("{} hits {amount} ({absorbed} blocked).", name(by))
                        } else {
                            format!("{} hits you for {amount}.", name(by))
                        }
                    }
                }
                CombatEvent::BlockGained { amount } => format!("+{amount} block."),
                CombatEvent::EvadeGained => "You'll evade the next hit.".to_string(),
                CombatEvent::GrooveSettled { tier } => format!("Groove x{tier}."),
                CombatEvent::Reshuffled => "Reshuffle.".to_string(),
                CombatEvent::PlayerDefeated => "You fall...".to_string(),
                CombatEvent::EnemyStruck { .. }
                | CombatEvent::DefenceExpired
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
    feedback
        .card_flashes
        .retain(|(_, t)| now - t < FLASH_SECONDS);
    if feedback
        .player_flash
        .is_some_and(|t| now - t >= FLASH_SECONDS)
    {
        feedback.player_flash = None;
    }
}

// The enemy row (combat FR-021).

/// The lines under an enemy: name, HP, whether it is targeted, its state.
fn enemy_lines(combat: &Combat, i: usize) -> String {
    let e = combat.enemies()[i];
    let mut lines = vec![
        e.kind.name().to_string(),
        format!("HP {}/{}", e.hp, e.kind.max_hp()),
    ];
    if combat.targeting() == Targeting::Focus(e.id) {
        lines.push("FOCUSED (Tab)".into());
    }
    if e.staggered {
        lines.push("STAGGERED".into());
    } else if let [a, b] = combat.bat_opening(e.id)[..] {
        lines.push(format!("Airborne; lands on {a} and {b}"));
    } else if e.winding_up() {
        lines.push("Winding up: SPLAT next".into());
    } else if combat
        .notes()
        .iter()
        .any(|n| n.enemy == e.id && n.by == Move::Splat)
    {
        lines.push("SPLAT can't be parried".into());
    }
    lines.join("\n")
}

/// Whether the enemy at row place `i` is what the next Attack would hit.
fn is_target(run: &RunState, visual: f64, i: usize) -> bool {
    let combat = run.combat();
    let slot = current_slot(&run.encounter, visual).unwrap_or(1);
    combat.enemies().get(i).map(|e| e.id) == combat.target_at(slot)
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn draw_enemies(
    run: Res<RunState>,
    art: Res<Art>,
    feedback: Res<Feedback>,
    conductor: Res<Conductor>,
    settings: Res<Settings>,
    mut panels: Query<(
        &EnemyPanel,
        &mut Visibility,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut sprites: Query<(&EnemySprite, &mut ImageNode)>,
    mut texts: Query<(&EnemyText, &mut Text)>,
) {
    let combat = run.combat();
    let enemies = combat.enemies();
    let visual = settings.visual_time(&conductor);
    for (panel, mut vis, mut bg, mut border) in &mut panels {
        let Some(e) = enemies.get(panel.0) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        let flashing = feedback.enemy_flashes.iter().any(|(id, _)| *id == e.id);
        bg.set_if_neq(BackgroundColor(if flashing {
            palette::FLASH
        } else {
            palette::TILE
        }));
        border.set_if_neq(BorderColor::all(if is_target(&run, visual, panel.0) {
            palette::GOLD
        } else {
            palette::TILE_EDGE
        }));
    }
    for (sprite, mut image) in &mut sprites {
        if let Some(e) = enemies.get(sprite.0) {
            let handle = art.enemy(e.kind);
            if image.image != handle {
                image.image = handle;
            }
        }
    }
    for (t, mut text) in &mut texts {
        if t.0 < enemies.len() {
            set_text(&mut text, enemy_lines(combat, t.0));
        }
    }
}

// The timeline (combat FR-021, FR-022; beat-and-timing FR-014, FR-015).

/// The execution slot whose window or beat `t` is in, if any.
fn current_slot(encounter: &Encounter, t: f64) -> Option<u8> {
    let p = encounter.position(t)?;
    (!p.preview).then(|| (p.bar - 1) * BEATS_PER_MEASURE as u8 + p.beat)
}

/// What a timeline cell shows.
#[derive(Clone, Debug, PartialEq)]
struct CellView {
    background: Color,
    icon: Option<Icon>,
    text: String,
    text_color: Color,
    /// The key that plays it, and that key's colour.
    key: Option<(&'static str, Color)>,
}

fn grade_label(grade: Grade) -> (&'static str, Color) {
    match grade {
        Grade::Perfect => ("PERFECT", palette::GOLD),
        Grade::Good => ("GOOD", palette::BLOCK),
    }
}

const MISS_LABEL: (&str, Color) = ("MISS", palette::HP);

/// The cell for `slot` at visual time `visual`: hidden until the preview
/// reveals it (combat FR-008).
fn cell_view(encounter: &Encounter, slot: u8, visual: f64) -> CellView {
    let combat = encounter.combat();
    let mut view = CellView {
        background: palette::CARD_DIM,
        icon: None,
        text: String::new(),
        text_color: palette::SUBTLE,
        key: None,
    };
    let over = combat.outcome().is_some();
    if !over && !encounter.is_revealed(slot, visual) {
        view.text = "?".into();
        return view;
    }
    let grade = |view: &mut CellView, (label, color): (&str, Color)| {
        view.text = label.into();
        view.text_color = color;
    };
    if let Some(i) = combat.note_at(slot) {
        let n = combat.notes()[i];
        view.background = if n.by == Move::Splat {
            palette::SPLAT
        } else {
            palette::WARNING
        };
        view.icon = Some(Icon::for_move(n.by));
        view.key = n.parryable().then_some(("SPACE", palette::PARRY));
        view.text = format!("{} {}", n.by.name(), n.by.damage());
        view.text_color = palette::TEXT;
        match n.state {
            NoteState::Played(g) => grade(&mut view, grade_label(g)),
            NoteState::Missed => grade(&mut view, MISS_LABEL),
            NoteState::Landed => view.text = "landed".into(),
            NoteState::Pending | NoteState::Removed => {}
        }
        return view;
    }
    view.background = palette::OPEN;
    match combat.play_at(slot) {
        Some(Play::Fired {
            place,
            card,
            grade: g,
        }) => {
            view.background = palette::KEYS[place].mix(&palette::TILE, 0.65);
            view.icon = Some(Icon::for_card(card));
            view.key = Some((CARD_KEY_NAMES[place], palette::KEYS[place]));
            grade(&mut view, grade_label(g));
        }
        Some(Play::Missed) => {
            view.background = palette::CARD_DIM;
            grade(&mut view, MISS_LABEL);
        }
        None if visual > encounter.slot_time(slot) + WINDOW || over => {
            view.background = palette::TILE;
            view.text = "rest".into();
        }
        None => {
            let bat = combat
                .enemies()
                .iter()
                .any(|e| combat.bat_opening(e.id).contains(&slot));
            view.text = if bat {
                "Bat lands".into()
            } else if slot == FINISHER_SLOT && combat.finisher_ready(slot) {
                "finisher".into()
            } else {
                "open".into()
            };
            view.text_color = palette::TEXT;
            view.key = Some(("any", palette::SUBTLE));
        }
    }
    view
}

/// Where the playhead is drawn, in pixels from the timeline's left edge:
/// over a slot's centre exactly at the time of that slot's beat, from
/// `first`, the time of slot 1 (beat-and-timing FR-015). `None` outside the
/// two bars.
fn playhead_x(first: f64, beat: f64, visual: f64) -> Option<f32> {
    let end = first + f64::from(SLOTS) * beat;
    if visual < first - beat / 2.0 || visual > end {
        return None;
    }
    let slots = ((visual - first) / beat) as f32;
    let x = CELL_WIDTH / 2.0 + slots * CELL_PITCH;
    Some(x.clamp(
        0.0,
        f32::from(SLOTS) * CELL_PITCH - (CELL_PITCH - CELL_WIDTH),
    ))
}

/// How full a slot's approach fill is: from 0 a beat before its time to 1
/// exactly on it (beat-and-timing FR-015).
fn approach(slot_time: f64, beat: f64, visual: f64) -> f32 {
    (1.0 - (slot_time - visual) / beat).clamp(0.0, 1.0) as f32
}

/// The line above the timeline: which half of the round, bar and beat.
fn phase_line(encounter: &Encounter, visual: f64) -> String {
    match encounter.position(visual) {
        Some(p) if p.preview => format!("PREVIEW   bar {} . beat {}   - watch", p.bar, p.beat),
        Some(p) => format!("EXECUTION   bar {} . beat {}   - play!", p.bar, p.beat),
        None => "get ready".to_string(),
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn draw_timeline(
    run: Res<RunState>,
    art: Res<Art>,
    conductor: Res<Conductor>,
    settings: Res<Settings>,
    mut cells: Query<(&Cell, &mut BackgroundColor, &mut BorderColor), Without<CellFill>>,
    mut fills: Query<
        (&CellFill, &mut Node, &mut BackgroundColor),
        (Without<Cell>, Without<Playhead>),
    >,
    mut playhead: Query<
        (&mut Node, &mut Visibility),
        (With<Playhead>, Without<CellFill>, Without<CellIcon>),
    >,
    mut icons: Query<(&CellIcon, &mut ImageNode, &mut Visibility), Without<Playhead>>,
    mut texts: ParamSet<(
        Query<(&CellText, &mut Text, &mut TextColor)>,
        Query<(&CellKey, &mut Text, &mut TextColor)>,
        Query<&mut Text, With<PhaseLine>>,
    )>,
) {
    let encounter = &run.encounter;
    let combat = encounter.combat();
    let visual = settings.visual_time(&conductor);
    let executing = encounter.position(visual).is_some_and(|p| !p.preview);
    let current = current_slot(encounter, visual);
    let views: Vec<CellView> = (1..=SLOTS)
        .map(|s| cell_view(encounter, s, visual))
        .collect();
    let view = |slot: u8| &views[usize::from(slot - 1)];
    for (cell, mut bg, mut border) in &mut cells {
        bg.set_if_neq(BackgroundColor(view(cell.0).background));
        border.set_if_neq(BorderColor::all(if current == Some(cell.0) {
            palette::TEXT
        } else {
            palette::TILE_EDGE
        }));
    }
    // beat-and-timing FR-015: the approach fill of each slot still to play.
    for (fill, mut node, mut bg) in &mut fills {
        let slot = fill.0;
        let waiting = match combat.note_at(slot) {
            Some(i) => {
                let n = combat.notes()[i];
                n.is_pending().then_some(if n.parryable() {
                    palette::PARRY
                } else {
                    palette::SPLAT
                })
            }
            // An open slot waits until a card fires or its window passes.
            None => (combat.play_at(slot).is_none()
                && visual <= encounter.slot_time(slot) + WINDOW)
                .then_some(palette::GOLD),
        };
        let (level, color) = match waiting {
            Some(c) if executing && combat.outcome().is_none() => (
                approach(encounter.slot_time(slot), run.beat_seconds, visual),
                c.with_alpha(0.45),
            ),
            _ => (0.0, Color::NONE),
        };
        let height = Val::Percent(level * 100.0);
        if node.height != height {
            node.height = height;
        }
        bg.set_if_neq(BackgroundColor(color));
    }
    if let Ok((mut node, mut vis)) = playhead.single_mut() {
        let first = if executing {
            encounter.slot_time(1)
        } else {
            encounter.reveal_time(1)
        };
        match playhead_x(first, run.beat_seconds, visual) {
            Some(x) => {
                let left = Val::Px(x - 2.0);
                if node.left != left {
                    node.left = left;
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (icon, mut image, mut vis) in &mut icons {
        match view(icon.0).icon {
            Some(i) => {
                let handle = art.icon(i);
                if image.image != handle {
                    image.image = handle;
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (t, mut text, mut color) in &mut texts.p0() {
        let v = view(t.0);
        set_text(&mut text, v.text.clone());
        color.set_if_neq(TextColor(v.text_color));
    }
    for (k, mut text, mut color) in &mut texts.p1() {
        let (key, c) = view(k.0).key.unwrap_or(("", palette::TEXT));
        set_text(&mut text, key);
        color.set_if_neq(TextColor(c));
    }
    if let Ok(mut text) = texts.p2().single_mut() {
        set_text(&mut text, phase_line(encounter, visual));
    }
}

/// Changes a text only when its content differs, so unchanged text is not
/// laid out again every frame.
fn set_text(text: &mut Mut<Text>, value: impl Into<String>) {
    let value = value.into();
    if text.0 != value {
        text.0 = value;
    }
}

// The player (combat FR-015, FR-016).

fn draw_player(
    run: Res<RunState>,
    feedback: Res<Feedback>,
    mut line: Query<&mut BackgroundColor, With<PlayerLine>>,
    mut text: Query<&mut Text, With<PlayerText>>,
) {
    let combat = run.combat();
    let player = combat.player();
    if let Ok(mut bg) = line.single_mut() {
        bg.set_if_neq(BackgroundColor(if feedback.player_flash.is_some() {
            palette::FLASH
        } else {
            palette::PANEL
        }));
    }
    if let Ok(mut text) = text.single_mut() {
        let mut parts = vec![format!("HP {}", player.hp)];
        if player.block > 0 {
            parts.push(format!("Block {}", player.block));
        }
        if player.evade {
            parts.push("EVADE".into());
        }
        if let Some(fill) = combat.fill_bonus() {
            parts.push(format!("Fill +{fill}"));
        }
        set_text(&mut text, parts.join("   "));
    }
}

// The hand (drummer-starter-deck FR-005, combat FR-022).

/// What a hand place shows.
fn place_lines(combat: &Combat, place: usize) -> (Option<Card>, String, String) {
    match combat.hand()[place] {
        Some(card) => (Some(card), card.name().to_string(), card.text().to_string()),
        None => (None, "(empty)".to_string(), String::new()),
    }
}

#[allow(clippy::type_complexity)]
fn draw_hand(
    run: Res<RunState>,
    art: Res<Art>,
    feedback: Res<Feedback>,
    mut slots: Query<(&HandSlot, &mut BackgroundColor)>,
    mut icons: Query<(&SlotIcon, &mut ImageNode, &mut Visibility)>,
    mut names: Query<(&SlotName, &mut Text), Without<SlotText>>,
    mut texts: Query<(&SlotText, &mut Text), Without<SlotName>>,
) {
    let combat = run.combat();
    for (slot, mut bg) in &mut slots {
        let flashing = feedback.card_flashes.iter().any(|(p, _)| *p == slot.0);
        let color = if flashing {
            palette::KEYS[slot.0].mix(&palette::CARD, 0.5)
        } else if combat.hand()[slot.0].is_some() {
            palette::CARD
        } else {
            palette::CARD_DIM
        };
        bg.set_if_neq(BackgroundColor(color));
    }
    for (slot, mut image, mut vis) in &mut icons {
        match combat.hand()[slot.0] {
            Some(card) => {
                let handle = art.icon(Icon::for_card(card));
                if image.image != handle {
                    image.image = handle;
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (slot, mut text) in &mut names {
        set_text(&mut text, place_lines(combat, slot.0).1);
    }
    for (slot, mut text) in &mut texts {
        set_text(&mut text, place_lines(combat, slot.0).2);
    }
}

// The top bar (demo FR-009, beat-and-timing FR-013).

fn draw_top_bar(
    run: Res<RunState>,
    conductor: Res<Conductor>,
    settings: Res<Settings>,
    mut texts: Query<(&TopText, &mut Text)>,
    mut beat_pips: Query<(&BeatPip, &mut BackgroundColor, &mut BorderColor)>,
) {
    let combat = run.combat();
    let player = combat.player();
    for (which, mut text) in &mut texts {
        let value = match which {
            TopText::Hp => format!("HP {}/{}", player.hp, PLAYER_MAX_HP),
            TopText::Block => {
                if player.evade {
                    format!("Block {}  Evade", player.block)
                } else {
                    format!("Block {}", player.block)
                }
            }
            TopText::Groove => format!("Groove x{}", combat.groove().tier()),
            TopText::Gold => format!("Gold {}", run.gold),
            TopText::Room => format!("{} - Round {}", run.current_room().name, combat.round()),
        };
        set_text(&mut text, value);
    }

    let visual = settings.visual_time(&conductor);
    let beat = (visual / run.beat_seconds).floor();
    let since = visual - beat * run.beat_seconds;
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
            bg.set_if_neq(BackgroundColor(palette::DIM));
            border.set_if_neq(BorderColor::all(if pip.0 == 0 {
                palette::GOLD.with_alpha(0.4)
            } else {
                palette::DIM
            }));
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
    let target = match combat.targeting() {
        Targeting::Auto => "Target: auto (Tab to focus)".to_string(),
        Targeting::Focus(id) => match combat.enemy(id) {
            Some(e) => format!("Target: {} (Tab)", e.kind.name()),
            None => "Target: auto".to_string(),
        },
    };
    let lines = [
        target,
        format!(
            "Draw {}   Discard {}",
            combat.draw_pile(),
            combat.discard_pile()
        ),
    ];
    if let Ok(mut text) = status.single_mut() {
        set_text(&mut text, lines.join("\n"));
    }
    if let Ok(mut text) = log.single_mut() {
        set_text(
            &mut text,
            feedback.log.iter().cloned().collect::<Vec<_>>().join("\n"),
        );
    }
}

fn draw_overlay(
    run: Res<RunState>,
    mut banner: Query<&mut Text, With<Banner>>,
    mut overlay: Query<&mut BackgroundColor, With<Overlay>>,
) {
    let backdrop = if run.paused {
        palette::BACKGROUND.with_alpha(0.75)
    } else if run.ending.is_some() {
        // Light enough to watch the playhead finish the execution.
        palette::BACKGROUND.with_alpha(0.35)
    } else {
        Color::NONE
    };
    if let Ok(mut bg) = overlay.single_mut() {
        bg.set_if_neq(BackgroundColor(backdrop));
    }
    if let Ok(mut text) = banner.single_mut() {
        let value = if run.paused {
            "PAUSED - Esc to resume".to_string()
        } else if let Some(ending) = run.ending {
            ending_banner(ending.outcome)
        } else {
            String::new()
        };
        set_text(&mut text, value);
    }
}

/// The banner while a room's last execution plays out (demo FR-005).
fn ending_banner(outcome: Outcome) -> String {
    match outcome {
        Outcome::Cleared { gold } => format!("ROOM CLEARED  +{gold} gold"),
        Outcome::Defeated => "DEFEATED".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crypt_core::card::Card::*;
    use crypt_core::content::room_1;

    const BEAT: f64 = 0.75;

    fn encounter() -> Encounter {
        let combat = Combat::with_draw_order(
            &room_1(),
            vec![StickStrike, GuardRoll, KickDrum, DrumFill],
            30,
        );
        Encounter::start(combat, BEAT, 0.0)
    }

    #[test]
    fn cells_stay_hidden_until_the_preview_reveals_them() {
        let e = encounter();
        assert_eq!(cell_view(&e, 1, 0.0).text, "open");
        assert_eq!(cell_view(&e, 2, 0.0).text, "?");
        assert_eq!(cell_view(&e, 2, BEAT).text, "Swoop 2");
        assert_eq!(cell_view(&e, 2, BEAT).icon, Some(Icon::Swoop));
        assert_eq!(cell_view(&e, 2, BEAT).key, Some(("SPACE", palette::PARRY)));
        assert_eq!(cell_view(&e, 8, 6.9 * BEAT).text, "?");
    }

    #[test]
    fn open_cells_show_the_bat_landing_and_the_finisher() {
        let e = encounter();
        let late = 7.0 * BEAT;
        assert_eq!(cell_view(&e, 3, late).text, "Bat lands");
        assert_eq!(cell_view(&e, 1, late).text, "open");
        assert_eq!(cell_view(&e, 1, late).key, Some(("any", palette::SUBTLE)));
    }

    #[test]
    fn a_fired_card_shows_its_icon_key_and_grade() {
        let mut e = encounter();
        let t1 = e.slot_time(1);
        e.update(t1, &[crypt_core::encounter::Key::Card(0)]);
        let v = cell_view(&e, 1, t1);
        assert_eq!(v.icon, Some(Icon::Strike));
        assert_eq!(v.key, Some(("D", palette::KEYS[0])));
        assert_eq!(v.text, "PERFECT");
        // An open slot left alone shows a rest once its window has passed.
        let t3 = e.slot_time(3);
        assert_eq!(cell_view(&e, 3, t3 + 0.2).text, "rest");
    }

    #[test]
    fn a_missed_parry_shows_miss() {
        let mut e = encounter();
        let t2 = e.slot_time(2);
        e.update(t2 + 0.2, &[]);
        assert_eq!(cell_view(&e, 2, t2 + 0.2).text, "MISS");
    }

    #[test]
    fn the_playhead_crosses_each_slot_centre_on_its_beat() {
        let x = |t| playhead_x(10.0, BEAT, t);
        assert_eq!(x(10.0), Some(CELL_WIDTH / 2.0));
        assert_eq!(
            x(10.0 + 3.0 * BEAT),
            Some(CELL_WIDTH / 2.0 + 3.0 * CELL_PITCH)
        );
        assert_eq!(x(10.0 - BEAT), None, "before the bars");
        assert_eq!(x(10.0 + 8.0 * BEAT + 0.01), None, "after them");
    }

    #[test]
    fn the_approach_fill_is_full_exactly_on_time() {
        assert_eq!(approach(5.0, 0.75, 4.0), 0.0, "more than a beat early");
        assert_eq!(approach(5.0, 0.75, 4.625), 0.5);
        assert_eq!(approach(5.0, 0.75, 5.0), 1.0);
        assert_eq!(approach(5.0, 0.75, 5.2), 1.0);
    }

    #[test]
    fn the_phase_line_says_preview_or_execution() {
        let e = encounter();
        assert_eq!(phase_line(&e, 0.0), "PREVIEW   bar 1 . beat 1   - watch");
        assert_eq!(
            phase_line(&e, 9.0 * BEAT),
            "EXECUTION   bar 1 . beat 2   - play!"
        );
        assert_eq!(current_slot(&e, 9.0 * BEAT), Some(2));
        assert_eq!(current_slot(&e, 13.0 * BEAT), Some(6));
        assert_eq!(current_slot(&e, 1.0), None);
    }

    #[test]
    fn the_hand_shows_each_card_and_empty_places() {
        let c = Combat::with_draw_order(&room_1(), vec![StickStrike], 30);
        assert_eq!(
            place_lines(&c, 0),
            (
                Some(StickStrike),
                "Stick Strike".into(),
                "4 dmg. Perfect +2".into()
            )
        );
        assert_eq!(place_lines(&c, 1).1, "(empty)");
    }

    #[test]
    fn the_ending_banner_names_the_outcome() {
        assert_eq!(
            ending_banner(Outcome::Cleared { gold: 20 }),
            "ROOM CLEARED  +20 gold"
        );
        assert_eq!(ending_banner(Outcome::Defeated), "DEFEATED");
    }

    #[test]
    fn enemy_lines_show_hp_focus_and_state() {
        let mut c = encounter().combat().clone();
        assert_eq!(
            enemy_lines(&c, 0),
            "Bat\nHP 6/6\nAirborne; lands on 3 and 7"
        );
        assert_eq!(enemy_lines(&c, 1), "Skeleton\nHP 14/14");
        assert_eq!(
            enemy_lines(&c, 2),
            "Green Slime\nHP 20/20\nWinding up: SPLAT next"
        );
        c.cycle_focus();
        c.cycle_focus();
        assert_eq!(enemy_lines(&c, 1), "Skeleton\nHP 14/14\nFOCUSED (Tab)");
    }
}
