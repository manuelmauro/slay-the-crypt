//! The in-room screen: the enemy row, the staff, the player, the hand, the
//! HUD and feedback (demo FR-009, FR-010; combat FR-021, FR-022;
//! beat-and-timing FR-013, FR-014).

use std::collections::VecDeque;

use bevy::prelude::*;
use crypt_core::card::{Card, CardColor, Style};
use crypt_core::combat::{
    Combat, CombatEvent, Grade, HAND_SIZE, Note, NoteState, Outcome, Owner, Phase, SLOTS,
};
use crypt_core::content::{BEATS_PER_MEASURE, BEATS_PER_SLOT, MAX_ENEMIES, PLAYER_MAX_HP};
use crypt_core::encounter::Step;
use crypt_core::enemy::{EnemyId, EnemyKind, Move};
use crypt_core::guide::{Example, count, counts};
use crypt_core::inspect::{describe, move_line};

use crate::art::{Art, Icon};
use crate::conductor::{Conductor, Settings};
use crate::input::{color_label, parry_label};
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
                    draw_staff,
                    draw_player,
                    draw_hand,
                    draw_top_bar,
                    draw_side,
                    draw_legend,
                    draw_overlay,
                    draw_reward,
                )
                    .chain()
                    .run_if(in_state(AppState::Run))
                    .run_if(resource_exists::<RunState>),
            );
    }
}

const ENEMY_WIDTH: f32 = 206.0;
const CELL_WIDTH: f32 = 74.0;
/// The key label's font size.
const KEY_SIZE: f32 = 15.0;
const FLASH_SECONDS: f64 = 0.18;
const LOG_LINES: usize = 14;
/// Log lines shown while composing, under the inspector.
const COMPOSING_LOG_LINES: usize = 5;

#[derive(Resource, Default)]
struct Feedback {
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
struct EnemyText(usize);

/// The parts of the staff cell for a slot, 1 to 8.
#[derive(Component)]
struct Cell(u8);
#[derive(Component)]
struct CellIcon(u8);
#[derive(Component)]
struct CellText(u8);
/// The approach fill of a slot's note (beat-and-timing FR-015).
#[derive(Component)]
struct CellFill(u8);
/// The key that plays a slot's note.
#[derive(Component)]
struct CellKey(u8);
/// The line sweeping across the staff while performing.
#[derive(Component)]
struct Playhead;

/// Distance between the left edges of neighbouring staff cells.
const CELL_PITCH: f32 = CELL_WIDTH + 6.0;

#[derive(Component)]
struct PlayerLine;
#[derive(Component)]
struct PlayerText;

#[derive(Component)]
struct HandSlot(usize);
/// A line of the controls legend: composing's, or performing's.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Legend {
    Compose(usize),
    Perform(usize),
}
/// Lines in each part of the legend.
const LEGEND_LINES: usize = 6;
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
/// The description of the slot under the cursor (onboarding FR-009).
#[derive(Component)]
struct Inspector;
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
            reward_screen(root, &art);
        });
}

// The reward screen (card-rewards FR-005).

#[derive(Component)]
struct RewardScreen;
#[derive(Component)]
struct RewardIcon(usize);
/// A line of an offered card: its title, its text or its style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Title,
    Text,
    Style,
}
#[derive(Component)]
struct RewardLine(usize, Line);
#[derive(Component)]
struct RewardFooter;
#[derive(Component)]
struct RewardCard(usize);

fn reward_screen(root: &mut ChildSpawnerCommands, art: &Art) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(26.0),
            ..default()
        },
        BackgroundColor(palette::BACKGROUND.with_alpha(0.94)),
        GlobalZIndex(10),
        Visibility::Hidden,
        RewardScreen,
    ))
    .with_children(|screen| {
        screen.spawn(ui::text("ROOM CLEARED", 40.0, palette::GOLD));
        screen.spawn(ui::text(
            "Take a card into your deck",
            20.0,
            palette::SUBTLE,
        ));
        screen
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(18.0),
                ..default()
            })
            .with_children(|row| {
                for i in 0..3 {
                    reward_card(row, i, art);
                }
            });
        screen.spawn((ui::text("", 18.0, palette::TEXT), RewardFooter));
    });
}

fn reward_card(row: &mut ChildSpawnerCommands, i: usize, art: &Art) {
    row.spawn((
        Node {
            width: Val::Px(300.0),
            height: Val::Px(170.0),
            border: UiRect::all(Val::Px(3.0)),
            padding: UiRect::all(Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(palette::CARD),
        BorderColor::all(palette::GOLD.with_alpha(0.6)),
        Outline::new(Val::Px(3.0), Val::Px(3.0), Color::NONE),
        RewardCard(i),
    ))
    .with_children(|card| {
        card.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(6.0),
                right: Val::Px(10.0),
                ..default()
            },
            ui::text(format!("{}", i + 1), 26.0, palette::GOLD),
        ));
        card.spawn((
            ui::text("", 15.0, palette::TEXT),
            RewardLine(i, Line::Style),
        ));
        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|top| {
            top.spawn((
                Node {
                    width: Val::Px(48.0),
                    height: Val::Px(48.0),
                    ..default()
                },
                ImageNode::new(art.icon(Icon::Strike)),
                RewardIcon(i),
            ));
            top.spawn((
                ui::text("", 21.0, palette::TEXT),
                RewardLine(i, Line::Title),
            ));
        });
        card.spawn((
            ui::text("", 15.0, palette::SUBTLE),
            RewardLine(i, Line::Text),
        ));
    });
}

/// The colour a style is shown in.
fn style_color(style: Option<Style>) -> Color {
    match style {
        Some(Style::Groove) => palette::GROOVE,
        Some(Style::Syncopation) => palette::GOLD,
        Some(Style::Control) => palette::BLOCK,
        None => palette::SUBTLE,
    }
}

/// What an offered card shows: its name and pattern, its text, and its
/// style (card-rewards FR-005), and whether it brings a new key into the
/// deck.
fn reward_view(card: Card, deck: &[Card], pad: bool) -> (String, String, String) {
    let style = card.style().map_or("", Style::name).to_uppercase();
    let color = card.color();
    let style = if deck.iter().any(|c| c.color() == color) {
        style
    } else {
        format!("{style}  -  NEW KEY {}", color_label(color, pad))
    };
    (
        format!("{}  {}", card.name(), card.pattern_text()),
        card.text().to_string(),
        style,
    )
}

fn reward_footer(deck: usize, pad: bool) -> String {
    if pad {
        format!("Deck: {deck} cards      D-pad: choose      A: take it      B: skip")
    } else {
        format!("Deck: {deck} cards      1-3 or Enter: take a card      Backspace: skip")
    }
}

fn draw_reward(
    run: Res<RunState>,
    art: Res<Art>,
    mut screen: Query<&mut Visibility, With<RewardScreen>>,
    mut icons: Query<(&RewardIcon, &mut ImageNode)>,
    mut lines: Query<(&RewardLine, &mut Text, &mut TextColor), Without<RewardFooter>>,
    mut frames: Query<(&RewardCard, &mut BorderColor, &mut Outline)>,
    mut footer: Query<&mut Text, (With<RewardFooter>, Without<RewardLine>)>,
) {
    let Ok(mut visibility) = screen.single_mut() else {
        return;
    };
    let Some(cards) = run.reward else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    for (icon, mut image) in &mut icons {
        image.image = art.icon(Icon::for_card(cards[icon.0]));
    }
    for (frame, mut border, mut outline) in &mut frames {
        border.set_if_neq(BorderColor::all(palette::key(cards[frame.0].color())));
        let ring = ring(run.reward_cursor == frame.0);
        if outline.color != ring {
            outline.color = ring;
        }
    }
    for (&RewardLine(i, line), mut text, mut color) in &mut lines {
        let (title, body, style) = reward_view(cards[i], &run.deck, run.pad);
        let (value, tint) = match line {
            Line::Title => (title, palette::TEXT),
            Line::Text => (body, palette::SUBTLE),
            Line::Style => (style, style_color(cards[i].style())),
        };
        set_text(&mut text, value);
        color.0 = tint;
    }
    if let Ok(mut text) = footer.single_mut() {
        set_text(&mut text, reward_footer(run.deck.len(), run.pad));
    }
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
            p.spawn(ui::text("COMPOSE", 17.0, palette::GOLD));
            for i in 0..LEGEND_LINES {
                p.spawn((ui::text("", 13.0, palette::TEXT), Legend::Compose(i)));
            }
            p.spawn(ui::text("PERFORM", 17.0, palette::GOLD));
            for i in 0..LEGEND_LINES {
                p.spawn((ui::text("", 13.0, palette::TEXT), Legend::Perform(i)));
            }
            p.spawn(ui::text("RULES", 17.0, palette::GOLD));
            for line in [
                "A card lands on its last",
                "note. A Miss fails only",
                "that card. Clean so far?",
                "The last card: +3 finisher.",
                "Perfect parry: no damage,",
                "counter 2. Good: half.",
                "Clean turn: Groove +1,",
                "+1 attack damage per tier.",
            ] {
                p.spawn(ui::text(line, 13.0, palette::TEXT));
            }
        });
}

/// The composing controls, for the keyboard or a gamepad.
fn compose_legend(pad: bool) -> [&'static str; LEGEND_LINES] {
    if pad {
        [
            "LB/RB  pick a card",
            "A      place it at cursor",
            "D-pad  cursor, Up/Dn target",
            "B      take it back",
            "X      hear the staff",
            "Y      play the staff",
        ]
    } else {
        [
            "1-5    place card at cursor",
            "<- ->  move the cursor",
            "Up/Dn  change its target",
            "Bksp   take it back",
            "Space  hear the staff",
            "Enter  play the staff",
        ]
    }
}

/// The performing controls: a line per colour, then parry and pause. A
/// colour the deck has no card of yet is `None`, shown dimmed.
fn perform_legend(pad: bool) -> [(String, Option<CardColor>); LEGEND_LINES] {
    let color = |c: CardColor| {
        let who = match c {
            CardColor::Red | CardColor::Blue => "starter",
            CardColor::Yellow | CardColor::Green => "reward",
        };
        let kind = match c {
            CardColor::Red | CardColor::Yellow => "attacks",
            CardColor::Blue | CardColor::Green => "skills",
        };
        (
            format!("{:<6} {} {who} {kind}", color_label(c, pad), c.name()),
            Some(c),
        )
    };
    let (parry, pause) = if pad {
        ("LB/RB", "Start")
    } else {
        ("Space", "Esc")
    };
    [
        color(CardColor::Red),
        color(CardColor::Blue),
        color(CardColor::Yellow),
        color(CardColor::Green),
        (format!("{parry:<6} parry enemy notes"), None),
        (format!("{pause:<6} pause"), None),
    ]
}

/// A performing legend line's colour: its key's colour, dimmed while the
/// deck has no card of it.
fn legend_tint(deck: &[Card], color: Option<CardColor>) -> Color {
    match color {
        Some(c) if deck.iter().any(|card| card.color() == c) => palette::key(c),
        Some(c) => palette::key(c).with_alpha(0.35),
        None => palette::TEXT,
    }
}

/// Whether hand place `place` is outlined: the gamepad's selection, while
/// composing with a gamepad.
fn hand_selected(run: &RunState, place: usize) -> bool {
    run.pad && is_composing(run.combat()) && run.hand_cursor == place
}

/// The outline of a selected card, and of any other.
fn ring(selected: bool) -> Color {
    if selected { palette::TEXT } else { Color::NONE }
}

fn draw_legend(run: Res<RunState>, mut lines: Query<(&Legend, &mut Text, &mut TextColor)>) {
    let perform = perform_legend(run.pad);
    for (legend, mut text, mut color) in &mut lines {
        let (value, tint) = match *legend {
            Legend::Compose(i) => (compose_legend(run.pad)[i].to_string(), palette::TEXT),
            Legend::Perform(i) => {
                let (line, c) = perform[i].clone();
                (line, legend_tint(&run.deck, c))
            }
        };
        set_text(&mut text, value);
        color.set_if_neq(TextColor(tint));
    }
}

/// The enemy row, the staff with the count-in over both, and the player.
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
                row_gap: Val::Px(10.0),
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
                staff(stage, art);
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
                        o.spawn((ui::text("", 110.0, palette::TEXT), CountIn));
                    });
            });
            player_line(a, art);
        });
}

fn enemy_panel(row: &mut ChildSpawnerCommands, i: usize, art: &Art) {
    row.spawn((
        Node {
            width: Val::Px(ENEMY_WIDTH),
            height: Val::Px(186.0),
            border: UiRect::all(Val::Px(2.0)),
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
                width: Val::Px(80.0),
                height: Val::Px(80.0),
                ..default()
            },
            ImageNode::new(art.bat.clone()),
            EnemySprite(i),
        ));
        p.spawn((ui::text("", 14.0, palette::TEXT), EnemyText(i)));
    });
}

fn staff(parent: &mut ChildSpawnerCommands, art: &Art) {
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
                            right: Val::Px(3.0),
                            ..default()
                        },
                        ui::text("", KEY_SIZE, palette::GOLD),
                        CellKey(slot),
                    ));
                    // onboarding FR-007: each cell is labelled with its count.
                    let label = count(slot);
                    let color = if slot == 1 {
                        palette::GOLD
                    } else {
                        palette::SUBTLE
                    };
                    c.spawn(ui::text(label, 14.0, color));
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
            p.spawn((ui::text("", 13.0, palette::GOLD), Inspector));
            p.spawn(ui::text("LOG", 17.0, palette::GOLD));
            p.spawn((ui::text("", 13.0, palette::TEXT), SideLog));
        });
}

fn hand(root: &mut ChildSpawnerCommands, art: &Art) {
    root.spawn(Node {
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(10.0),
        padding: UiRect::vertical(Val::Px(8.0)),
        ..default()
    })
    .with_children(|h| {
        for i in 0..HAND_SIZE {
            h.spawn((
                Node {
                    width: Val::Px(232.0),
                    height: Val::Px(96.0),
                    border: UiRect::all(Val::Px(3.0)),
                    padding: UiRect::all(Val::Px(6.0)),
                    column_gap: Val::Px(8.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::CARD),
                BorderColor::all(palette::DIM),
                Outline::new(Val::Px(3.0), Val::Px(3.0), Color::NONE),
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
                    ui::text(format!("{}", i + 1), 20.0, palette::GOLD),
                ));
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
                    t.spawn((ui::text("", 13.0, palette::TEXT), SlotText(i)));
                });
            });
        }
    });
}

// Feedback from resolved steps.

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
    for RoomStep { room, step } in steps.read() {
        let events = match step {
            Step::Note { events, .. } | Step::MeasureEnd { events } => events,
        };
        for event in events {
            let name = |id: &EnemyId| enemy_name(&run, *room, *id);
            let line = match event {
                CombatEvent::TurnBegan { turn } => format!("-- Turn {turn} --"),
                CombatEvent::CardResolved { card, grade } => {
                    let g = if *grade == Grade::Perfect {
                        "Perfect"
                    } else {
                        "Good"
                    };
                    format!("{} ({g}).", card.name())
                }
                CombatEvent::CardFailed { card } => format!("{} fails.", card.name()),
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
                CombatEvent::HpLost { amount } => {
                    feedback.player_flash = Some(now);
                    format!("You lose {amount} HP.")
                }
                CombatEvent::BlockGained { amount } => format!("+{amount} block."),
                CombatEvent::EvadeGained => "You'll evade the next hit.".to_string(),
                CombatEvent::GrooveSettled { tier } => format!("Groove x{tier}."),
                CombatEvent::Reshuffled => "Reshuffle.".to_string(),
                CombatEvent::PlayerDefeated => "You fall...".to_string(),
                CombatEvent::CallAnswered { enemy } => {
                    format!("You answer {}'s call!", name(enemy))
                }
                CombatEvent::CallUnanswered { enemy } => {
                    format!("No answer: {}'s drum solo!", name(enemy))
                }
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
    if feedback
        .player_flash
        .is_some_and(|t| now - t >= FLASH_SECONDS)
    {
        feedback.player_flash = None;
    }
}

// The enemy row (combat FR-021).

/// The lines under an enemy: name and HP, each move this measure and how to
/// answer it (onboarding FR-008), and its state.
fn enemy_lines(combat: &Combat, i: usize) -> String {
    let e = combat.enemies()[i];
    let mut lines = vec![format!(
        "{}  HP {}/{}",
        e.kind.name(),
        e.hp,
        e.kind.max_hp()
    )];
    let mut notes: Vec<&Note> = combat
        .notes()
        .iter()
        .filter(|n| matches!(n.owner, Owner::Enemy(id, _) if id == e.id))
        .filter(|n| n.state != NoteState::Removed)
        .collect();
    notes.sort_by_key(|n| n.slot);
    // One entry per move, so a boss's call fits the panel.
    let mut moves: Vec<(Move, Vec<u8>)> = Vec::new();
    for n in notes {
        if let Owner::Enemy(_, m) = n.owner {
            match moves.iter_mut().find(|(seen, _)| *seen == m) {
                Some((_, slots)) => slots.push(n.slot),
                None => moves.push((m, vec![n.slot])),
            }
        }
    }
    for (m, slots) in moves {
        lines.extend(move_line(m, &slots));
    }
    if e.staggered {
        lines.push("STAGGERED".into());
    } else if let Some(open) = combat.bat_opening(e.id) {
        lines.push(format!("Airborne; open on {}", counts(&open)));
    } else if e.winding_up() {
        lines.push("Winding up: SPLAT next".into());
    } else if e.is_reactive() {
        lines.push("Echoes your first note".into());
    }
    // basement-enemies FR-006: the call's answer and the solo's damage.
    let answer = e.answer_slots();
    if !answer.is_empty() {
        let phase = if e.in_second_phase() { 2 } else { 1 };
        lines.push(format!("Answer on {} only", counts(&answer)));
        lines.push(format!("Else solo {} - phase {phase}", e.solo_damage()));
    }
    lines.join("\n")
}

#[allow(clippy::type_complexity)]
fn draw_enemies(
    run: Res<RunState>,
    art: Res<Art>,
    feedback: Res<Feedback>,
    mut panels: Query<(&EnemyPanel, &mut Visibility, &mut BackgroundColor)>,
    mut sprites: Query<(&EnemySprite, &mut ImageNode)>,
    mut texts: Query<(&EnemyText, &mut Text)>,
) {
    let combat = run.combat();
    let enemies = combat.enemies();
    for (panel, mut vis, mut bg) in &mut panels {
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
    }
    for (sprite, mut image) in &mut sprites {
        if let Some(e) = enemies.get(sprite.0) {
            image.image = art.enemy(e.kind);
        }
    }
    for (t, mut text) in &mut texts {
        if t.0 < enemies.len() {
            set_text(&mut text, enemy_lines(combat, t.0));
        }
    }
}

// The staff (combat FR-021, FR-022; beat-and-timing FR-014).

/// What a staff cell shows.
#[derive(Clone, Debug, PartialEq)]
pub struct CellView {
    pub background: Color,
    pub icon: Option<Icon>,
    pub text: String,
    pub text_color: Color,
    /// The key that plays its note, and that key's colour.
    pub key: Option<(&'static str, Color)>,
}

/// A staff cell that never changes, for the guide (onboarding FR-005): the
/// same size and layout as the staff's, labelled with `header`.
pub fn spawn_example(parent: &mut ChildSpawnerCommands, header: &str, view: CellView, art: &Art) {
    parent
        .spawn((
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
            BackgroundColor(view.background),
            BorderColor::all(palette::TILE_EDGE),
        ))
        .with_children(|c| {
            if let Some((key, color)) = view.key {
                c.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(2.0),
                        right: Val::Px(3.0),
                        ..default()
                    },
                    ui::text(key, KEY_SIZE, color),
                ));
            }
            c.spawn(ui::text(header, 14.0, palette::SUBTLE));
            let mut icon = c.spawn(Node {
                width: Val::Px(36.0),
                height: Val::Px(36.0),
                ..default()
            });
            if let Some(i) = view.icon {
                icon.insert(ImageNode::new(art.icon(i)));
            }
            c.spawn(ui::text(view.text, 12.0, view.text_color));
        });
}

fn grade_label(state: NoteState) -> Option<(&'static str, Color)> {
    match state {
        NoteState::Played(Grade::Perfect) => Some(("PERFECT", palette::GOLD)),
        NoteState::Played(Grade::Good) => Some(("GOOD", palette::BLOCK)),
        NoteState::Missed => Some(("MISS", palette::HP)),
        _ => None,
    }
}

impl CellView {
    fn empty() -> Self {
        CellView {
            background: palette::TILE,
            icon: None,
            text: String::new(),
            text_color: palette::TEXT,
            key: None,
        }
    }

    /// A card's note or rest; `label` is shown on its first slot. A note
    /// shows the key or button of its card's colour.
    fn card(card: Card, is_note: bool, label: Option<String>, pad: bool) -> Self {
        let mut view = CellView::empty();
        let color = card.color();
        view.background = palette::cell(color);
        if is_note {
            view.icon = Some(Icon::for_card(card));
            view.key = Some((color_label(color, pad), palette::key(color)));
        }
        if let Some(label) = label {
            view.text = label;
        } else if !is_note {
            view.text = "rest".into();
            view.text_color = palette::SUBTLE;
        }
        view
    }

    /// An enemy's note: its owner over its move and damage (combat FR-021,
    /// onboarding FR-008).
    fn enemy(kind: EnemyKind, m: Move, pad: bool) -> Self {
        CellView {
            background: if m.parryable() {
                palette::WARNING
            } else {
                palette::SPLAT
            },
            icon: Some(Icon::for_move(m)),
            text: format!("{}\n{} {}", kind.short_name(), m.name(), m.damage()),
            text_color: palette::TEXT,
            key: m.parryable().then_some((parry_label(pad), palette::PARRY)),
        }
    }
}

/// The first word of a card's name, as its first slot shows it.
fn short_card_name(card: Card) -> String {
    card.name().split(' ').next().unwrap_or("").to_string()
}

/// A guide example drawn as the staff draws it (onboarding FR-005).
pub fn example_view(example: Example) -> CellView {
    match example {
        Example::Note(card) => CellView::card(card, true, Some(short_card_name(card)), false),
        Example::Rest(card) => CellView::card(card, false, None, false),
        Example::Enemy(kind, m) => CellView::enemy(kind, m, false),
        Example::Empty => CellView::empty(),
    }
}

/// What staff cell `slot` shows, naming gamepad buttons if `pad`.
fn cell_view(combat: &Combat, slot: u8, pad: bool) -> CellView {
    let note = combat
        .notes()
        .iter()
        .find(|n| n.slot == slot && n.state != NoteState::Removed);
    let placement = combat
        .placement_at(slot)
        .map(|i| (i, combat.placements()[i]));
    let mut view = CellView::empty();
    if let Some((_, p)) = placement {
        let label = (slot == p.start).then(|| match p.target.and_then(|id| combat.enemy(id)) {
            Some(e) => format!("> {}", e.kind.name()),
            None => short_card_name(p.card),
        });
        view = CellView::card(p.card, p.note_slots().any(|s| s == slot), label, pad);
        // A failed card, or one left unplayed when the room ended (demo FR-005).
        if p.failed || (combat.outcome().is_some() && !p.resolved) {
            view.background = palette::CARD_DIM;
        }
    } else if combat.phase() == Phase::Composing
        && combat
            .enemies()
            .iter()
            .filter_map(|e| combat.bat_opening(e.id))
            .any(|o| o.contains(&slot))
    {
        view.background = palette::OPEN;
        view.text = "opening".into();
        view.text_color = palette::SUBTLE;
    } else if combat.answer_slots().contains(&slot) {
        // basement-enemies FR-006: where the call must be played back.
        view.background = palette::OPEN;
        view.text = "answer".into();
        view.text_color = palette::GOLD;
    }
    if let Some(n) = note
        && let Owner::Enemy(id, m) = n.owner
        && let Some(e) = combat.enemy(id)
    {
        view = CellView::enemy(e.kind, m, pad);
        if n.state == NoteState::Landed {
            view.text = format!("{}\nlanded", e.kind.short_name());
        }
    }
    if let Some((label, color)) = note.and_then(|n| grade_label(n.state)) {
        view.text = label.into();
        view.text_color = color;
    }
    view
}

/// Where the playhead is drawn, in pixels from the staff's left edge: over a
/// slot's centre exactly at that slot's time (beat-and-timing FR-015). `None`
/// outside the measure.
fn playhead_x(slot_one: f64, measure_end: f64, slot_len: f64, visual: f64) -> Option<f32> {
    if visual < slot_one - slot_len / 2.0 || visual > measure_end {
        return None;
    }
    let slots = ((visual - slot_one) / slot_len) as f32;
    let x = CELL_WIDTH / 2.0 + slots * CELL_PITCH;
    Some(x.clamp(
        0.0,
        f32::from(SLOTS) * CELL_PITCH - (CELL_PITCH - CELL_WIDTH),
    ))
}

/// How full a note's approach fill is: from 0 a beat before its time to 1
/// exactly on it (beat-and-timing FR-015).
fn approach(note_time: f64, beat: f64, visual: f64) -> f32 {
    (1.0 - (note_time - visual) / beat).clamp(0.0, 1.0) as f32
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn draw_staff(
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
    )>,
) {
    let combat = run.combat();
    let composing = combat.phase() == Phase::Composing;
    let performing = run.encounter.is_performing();
    // demo FR-005: after the room ends, the playhead finishes the bar.
    let sweeping = performing || run.ending.is_some() || run.audition.is_some();
    let visual = settings.visual_time(&conductor);
    for (cell, mut bg, mut border) in &mut cells {
        bg.set_if_neq(BackgroundColor(
            cell_view(combat, cell.0, run.pad).background,
        ));
        border.set_if_neq(BorderColor::all(if composing && run.cursor == cell.0 {
            palette::GOLD
        } else {
            palette::TILE_EDGE
        }));
    }
    // beat-and-timing FR-015: the approach fill of each note still to come.
    for (fill, mut node, mut bg) in &mut fills {
        let note = combat
            .notes()
            .iter()
            .find(|n| n.slot == fill.0 && n.is_pending() && combat.key_of(n).is_some());
        let (level, color) = match note {
            Some(n) if performing => (
                approach(run.encounter.slot_time(n.slot), run.beat_seconds, visual),
                match n.owner {
                    Owner::Player(p) => {
                        palette::key(combat.placements()[p].card.color()).with_alpha(0.45)
                    }
                    Owner::Enemy(..) => palette::PARRY.with_alpha(0.45),
                },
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
        // staff-sounds FR-008: an audition sweeps its own measure.
        let (slot_one, end) = match run.audition {
            Some(a) if !performing => (a.first, a.end(run.beat_seconds)),
            _ => (run.encounter.slot_time(1), run.encounter.measure_end()),
        };
        let x = sweeping
            .then(|| {
                playhead_x(
                    slot_one,
                    end,
                    run.beat_seconds * f64::from(BEATS_PER_SLOT),
                    visual,
                )
            })
            .flatten();
        match x {
            Some(x) => {
                node.left = Val::Px(x - 2.0);
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (icon, mut image, mut vis) in &mut icons {
        match cell_view(combat, icon.0, run.pad).icon {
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
        let view = cell_view(combat, t.0, run.pad);
        set_text(&mut text, view.text);
        color.set_if_neq(TextColor(view.text_color));
    }
    for (k, mut text, mut color) in &mut texts.p1() {
        let (key, c) = cell_view(combat, k.0, run.pad)
            .key
            .unwrap_or(("", palette::TEXT));
        set_text(&mut text, key);
        color.set_if_neq(TextColor(c));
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

// The player (combat FR-015..FR-017).

fn draw_player(
    run: Res<RunState>,
    feedback: Res<Feedback>,
    mut line: Query<&mut BackgroundColor, With<PlayerLine>>,
    mut text: Query<&mut Text, With<PlayerText>>,
) {
    let combat = run.combat();
    let player = combat.player();
    if let Ok(mut bg) = line.single_mut() {
        bg.0 = if feedback.player_flash.is_some() {
            palette::FLASH
        } else {
            palette::PANEL
        };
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

/// What a hand place shows (combat FR-009).
#[derive(Clone, Debug, PartialEq)]
struct PlaceView {
    card: Option<Card>,
    title: String,
    line: String,
    /// Whether it can be placed at the cursor right now.
    lit: bool,
}

fn place_view(combat: &Combat, place: usize, cursor: u8) -> PlaceView {
    if let Some(card) = combat.hand()[place] {
        return PlaceView {
            card: Some(card),
            title: format!("{}  {}", card.name(), card.pattern_text()),
            line: card.text().to_string(),
            lit: combat.check_place(place, cursor).is_ok(),
        };
    }
    // An empty place: its card is on the staff, or the deck ran short.
    match combat.placements().iter().find(|p| p.place == place) {
        Some(p) => PlaceView {
            card: Some(p.card),
            title: p.card.name().to_string(),
            line: format!("on the staff at {}", count(p.start)),
            lit: false,
        },
        None => PlaceView {
            card: None,
            title: "(empty)".to_string(),
            line: String::new(),
            lit: false,
        },
    }
}

#[allow(clippy::type_complexity)]
fn draw_hand(
    run: Res<RunState>,
    art: Res<Art>,
    mut slots: Query<(
        &HandSlot,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Outline,
    )>,
    mut icons: Query<(&SlotIcon, &mut ImageNode, &mut Visibility)>,
    mut names: Query<(&SlotName, &mut Text, &mut TextColor), Without<SlotText>>,
    mut texts: Query<(&SlotText, &mut Text, &mut TextColor), Without<SlotName>>,
) {
    let combat = run.combat();
    let view = |place: usize| place_view(combat, place, run.cursor);
    for (slot, mut bg, mut border, mut outline) in &mut slots {
        let v = view(slot.0);
        bg.0 = if v.lit {
            palette::CARD
        } else {
            palette::CARD_DIM
        };
        // Each card's border is its colour: the key that will play it.
        let edge = v
            .card
            .map_or(palette::DIM, |c| fade(palette::key(c.color()), v.lit));
        border.set_if_neq(BorderColor::all(edge));
        let ring = ring(hand_selected(&run, slot.0));
        if outline.color != ring {
            outline.color = ring;
        }
    }
    for (slot, mut image, mut vis) in &mut icons {
        let v = view(slot.0);
        match v.card {
            Some(card) => {
                image.image = art.icon(Icon::for_card(card));
                image.color = Color::WHITE.with_alpha(if v.lit { 1.0 } else { 0.4 });
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
    for (slot, mut text, mut color) in &mut names {
        let v = view(slot.0);
        set_text(&mut text, v.title);
        color.0 = fade(palette::TEXT, v.lit);
    }
    for (slot, mut text, mut color) in &mut texts {
        let v = view(slot.0);
        set_text(&mut text, v.line);
        color.0 = fade(palette::SUBTLE, v.lit);
    }
}

fn fade(color: Color, on: bool) -> Color {
    if on { color } else { color.with_alpha(0.4) }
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
            TopText::Room => format!(
                "{} - Turn {} - {} BPM",
                run.current_room().name,
                combat.turn(),
                run.tempo
            ),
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
            bg.0 = palette::DIM;
            *border = BorderColor::all(if pip.0 == 0 {
                palette::GOLD.with_alpha(0.4)
            } else {
                palette::DIM
            });
        }
    }
}

#[allow(clippy::type_complexity)]
fn draw_side(
    run: Res<RunState>,
    feedback: Res<Feedback>,
    mut status: Query<&mut Text, (With<SideStatus>, Without<SideLog>, Without<Inspector>)>,
    mut log: Query<&mut Text, (With<SideLog>, Without<SideStatus>, Without<Inspector>)>,
    mut inspector: Query<&mut Text, (With<Inspector>, Without<SideStatus>, Without<SideLog>)>,
) {
    let combat = run.combat();
    let composing = is_composing(run.combat());
    if let Ok(mut text) = inspector.single_mut() {
        set_text(&mut text, inspector_text(&run));
    }
    let mut lines = if combat.phase() == Phase::Composing {
        let (perform, listen) = if run.pad {
            ("Y", "X")
        } else {
            ("Enter", "Space")
        };
        vec![
            "COMPOSE".to_string(),
            format!("Place cards, then {perform}."),
            if run.audition.is_some() {
                format!("Listening... ({listen} stops)")
            } else {
                format!("{listen}: hear it first.")
            },
        ]
    } else {
        vec![
            "PERFORM".to_string(),
            "Hit each note in its colour.".to_string(),
            format!("Parry: {}", if run.pad { "LB/RB" } else { "Space" }),
        ]
    };
    if let Some(notice) = &run.notice {
        lines.push(format!("! {notice}"));
    }
    lines.push(format!(
        "Draw {}   Discard {}",
        combat.draw_pile(),
        combat.discard_pile()
    ));
    // card-rewards FR-006.
    lines.push(format!("Deck {} cards", run.deck.len()));
    if let Ok(mut text) = status.single_mut() {
        set_text(&mut text, lines.join("\n"));
    }
    if let Ok(mut text) = log.single_mut() {
        let shown = if composing {
            COMPOSING_LOG_LINES
        } else {
            LOG_LINES
        };
        let skip = feedback.log.len().saturating_sub(shown);
        set_text(
            &mut text,
            feedback
                .log
                .iter()
                .skip(skip)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
}

fn is_composing(combat: &Combat) -> bool {
    combat.phase() == Phase::Composing && combat.outcome().is_none()
}

/// onboarding FR-009: while composing, what is under the cursor.
fn inspector_text(run: &RunState) -> String {
    if !is_composing(run.combat()) || run.reward.is_some() {
        return String::new();
    }
    describe(run.combat(), run.cursor).join("\n")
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
    let counting = run.encounter.in_count_in(input);
    let backdrop = if run.paused || counting {
        palette::BACKGROUND.with_alpha(0.75)
    } else if run.ending.is_some() {
        // Light enough to watch the playhead finish the bar.
        palette::BACKGROUND.with_alpha(0.35)
    } else {
        Color::NONE
    };
    if let Ok(mut bg) = overlay.single_mut() {
        bg.set_if_neq(BackgroundColor(backdrop));
    }
    if let Ok(mut text) = count.single_mut() {
        let value = if run.paused {
            String::new()
        } else {
            run.encounter
                .count_in_number(visual)
                .map(|n| n.to_string())
                .unwrap_or_default()
        };
        set_text(&mut text, value);
    }
    if let Ok(mut text) = banner.single_mut() {
        let value = if run.paused {
            format!(
                "PAUSED - {} to resume",
                if run.pad { "Start" } else { "Esc" }
            )
        } else if let Some(ending) = run.ending {
            ending_banner(ending.outcome)
        } else if counting {
            format!("Turn {} - get ready", run.combat().turn())
        } else {
            String::new()
        };
        set_text(&mut text, value);
    }
}

/// The banner while a room's last measure plays out (demo FR-005).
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

    fn combat() -> Combat {
        Combat::with_draw_order(&room_1(), vec![StickStrike, GuardRoll, KickDrum], 30)
    }

    #[test]
    fn cells_show_enemy_notes_cards_rests_and_the_bat_opening() {
        let mut c = combat();
        assert_eq!(cell_view(&c, 3, false).text, "Bat\nSwoop 2");
        assert_eq!(cell_view(&c, 3, false).icon, Some(Icon::Swoop));
        assert_eq!(cell_view(&c, 4, false).text, "opening");
        assert_eq!(cell_view(&c, 1, false).icon, None);
        c.place(1, 6).unwrap(); // Guard Roll: note on 6, rest on 7
        assert_eq!(cell_view(&c, 6, false).icon, Some(Icon::Guard));
        assert_eq!(cell_view(&c, 6, false).text, "Guard");
        assert_eq!(cell_view(&c, 7, false).text, "rest");
        c.place(0, 1).unwrap(); // Stick Strike, aimed at the Bat
        assert_eq!(cell_view(&c, 1, false).text, "> Bat");
    }

    #[test]
    fn judged_notes_show_their_grade() {
        let mut c = combat();
        c.place(0, 1).unwrap();
        c.perform();
        let i = c.notes().iter().position(|n| n.slot == 1).unwrap();
        c.judge(i, crypt_core::combat::Judgement::Miss);
        assert_eq!(cell_view(&c, 1, false).text, "MISS");
        assert_eq!(
            cell_view(&c, 1, false).background,
            palette::CARD_DIM,
            "failed"
        );
    }

    #[test]
    fn a_placed_card_leaves_its_place_saying_where_it_went() {
        let mut c = combat();
        assert_eq!(place_view(&c, 1, 1).title, "Guard Roll  x.");
        assert!(place_view(&c, 1, 1).lit);
        c.place(1, 6).unwrap();
        let v = place_view(&c, 1, 1);
        assert_eq!(v.card, Some(GuardRoll));
        assert_eq!(v.line, "on the staff at 6");
        assert!(!v.lit);
        // The deck only had three cards: places 4 and 5 are empty.
        assert_eq!(place_view(&c, 3, 1).card, None);
        assert_eq!(place_view(&c, 3, 1).title, "(empty)");
        assert_eq!(place_view(&c, 0, 1).title, "Stick Strike  x", "unmoved");
    }

    #[test]
    fn the_playhead_crosses_each_slot_centre_at_its_time() {
        let eighth = 0.375;
        let x = |t| playhead_x(10.0, 13.0, eighth, t);
        assert_eq!(x(10.0), Some(CELL_WIDTH / 2.0));
        assert_eq!(
            x(10.0 + 3.0 * eighth),
            Some(CELL_WIDTH / 2.0 + 3.0 * CELL_PITCH)
        );
        assert_eq!(x(10.0 - eighth), None, "before the measure");
        assert_eq!(x(13.01), None, "after it");
    }

    #[test]
    fn the_approach_fill_is_full_exactly_on_time() {
        assert_eq!(approach(5.0, 0.75, 4.0), 0.0, "more than a beat early");
        assert_eq!(approach(5.0, 0.75, 4.625), 0.5);
        assert_eq!(approach(5.0, 0.75, 5.0), 1.0);
        assert_eq!(approach(5.0, 0.75, 5.2), 1.0);
    }

    #[test]
    fn notes_show_the_key_that_plays_them() {
        let mut c = combat();
        assert_eq!(
            cell_view(&c, 3, false).key,
            Some(("Sp", palette::PARRY)),
            "the Swoop"
        );
        c.place(0, 1).unwrap();
        let red = palette::key(CardColor::Red);
        assert_eq!(cell_view(&c, 1, false).key, Some(("J", red)));
        assert_eq!(cell_view(&c, 1, true).key, Some(("B", red)), "on a gamepad");
        c.place(1, 6).unwrap();
        assert_eq!(
            cell_view(&c, 6, false).key,
            Some(("F", palette::key(CardColor::Blue))),
            "a Guard Roll"
        );
        assert_eq!(cell_view(&c, 7, false).key, None, "a rest");
    }

    #[test]
    fn an_offered_card_shows_its_pattern_text_and_style() {
        let deck = crypt_core::card::starter_deck();
        let (title, line, style) = reward_view(Upstroke, &deck, false);
        assert_eq!(title, "Upstroke  .x.x");
        assert_eq!(line, "Starts on an odd beat. 9 dmg");
        assert_eq!(style, "SYNCOPATION  -  NEW KEY K", "the first yellow card");
        assert_eq!(
            reward_view(Upstroke, &deck, true).2,
            "SYNCOPATION  -  NEW KEY Y"
        );
        let mut deck = deck;
        deck.push(Push);
        assert_eq!(reward_view(Upstroke, &deck, false).2, "SYNCOPATION");
        assert_eq!(
            reward_footer(11, false),
            "Deck: 11 cards      1-3 or Enter: take a card      Backspace: skip"
        );
        assert_ne!(
            style_color(Some(Style::Groove)),
            style_color(Some(Style::Control))
        );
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
    fn enemy_lines_list_notes_and_state() {
        let c = combat();
        assert_eq!(
            enemy_lines(&c, 0),
            "Bat  HP 4/4\nSwoop 2 on 3, parry\nAirborne; open on 4 5"
        );
        assert_eq!(enemy_lines(&c, 1), "Skeleton  HP 8/8\nStrike 5 on 5, parry");
        assert_eq!(
            enemy_lines(&c, 2),
            "Green Slime  HP 6/6\nWinding up: SPLAT next"
        );
    }

    #[test]
    fn the_bone_drummer_shows_its_answer_and_solo() {
        let room = crypt_core::content::boss_room();
        let mut c = Combat::with_draw_order(&room, vec![StickStrike], 30);
        assert_eq!(
            enemy_lines(&c, 0),
            "Bone Drummer  HP 40/40\nCall 2 on 1 3, parry\nAnswer on 5 7 only\nElse solo 6 - phase 1"
        );
        assert_eq!(cell_view(&c, 5, false).text, "answer");
        assert_eq!(cell_view(&c, 6, false).text, "");
        c.place(0, 5).unwrap();
        assert_eq!(cell_view(&c, 5, false).text, "> Bone Drummer");
    }

    #[test]
    fn every_enemy_panel_line_fits_the_panel() {
        for room in crypt_core::content::run_rooms() {
            let c = Combat::with_draw_order(&room, vec![StickStrike], 30);
            for i in 0..c.enemies().len() {
                for line in enemy_lines(&c, i).lines() {
                    assert!(
                        line.len() <= crypt_core::inspect::PANEL_WIDTH,
                        "too wide: {line}"
                    );
                }
            }
        }
    }

    /// Wrong-answer: every colour lit, or none. Ruled-out-by: a starter
    /// deck lights red and blue, dims yellow and green, and a Push lights
    /// yellow.
    #[test]
    fn the_legend_dims_colours_the_deck_lacks() {
        let mut deck = crypt_core::card::starter_deck();
        let lit = |deck: &[Card], c| legend_tint(deck, Some(c)) == palette::key(c);
        assert!(lit(&deck, CardColor::Red) && lit(&deck, CardColor::Blue));
        assert!(!lit(&deck, CardColor::Yellow) && !lit(&deck, CardColor::Green));
        deck.push(Push);
        assert!(lit(&deck, CardColor::Yellow) && !lit(&deck, CardColor::Green));
        assert_eq!(legend_tint(&deck, None), palette::TEXT);
    }

    /// Wrong-answer: a legend that ignores the device, or names wrong keys.
    /// Ruled-out-by: the place line and the colour lines on each.
    #[test]
    fn the_legend_names_the_device_in_use() {
        assert_eq!(compose_legend(false)[0], "1-5    place card at cursor");
        assert_eq!(compose_legend(true)[1], "A      place it at cursor");
        assert_eq!(compose_legend(true)[5], "Y      play the staff");
        let keys = perform_legend(false);
        assert_eq!(keys[0].0, "J      red starter attacks");
        assert_eq!(keys[3].0, "D      green reward skills");
        assert_eq!(keys[4].0, "Space  parry enemy notes");
        assert_eq!(perform_legend(true)[2].0, "Y      yellow reward attacks");
        assert_eq!(perform_legend(true)[5].0, "Start  pause");
    }

    /// Wrong-answer: an outline without a gamepad, after composing, or on
    /// every card. Ruled-out-by: only the cursor's place, only with a pad,
    /// only while composing.
    #[test]
    fn only_the_gamepads_selected_card_is_outlined() {
        let mut run = RunState::new(7, 80);
        run.hand_cursor = 2;
        assert!(!hand_selected(&run, 2), "no gamepad yet");
        run.pad = true;
        assert!(hand_selected(&run, 2));
        assert!(!hand_selected(&run, 1));
        run.encounter.perform(0.0);
        assert!(!hand_selected(&run, 2), "performing");
        assert_eq!(ring(true), palette::TEXT);
        assert_eq!(ring(false), Color::NONE);
    }

    #[test]
    fn guide_examples_are_drawn_as_the_staff_draws_them() {
        let c = combat();
        let strike = example_view(Example::Enemy(EnemyKind::Skeleton, Move::Strike));
        assert_eq!(strike, cell_view(&c, 5, false));
        assert_eq!(strike.text, "Skeleton\nStrike 5");
        let splat = example_view(Example::Enemy(EnemyKind::GreenSlime, Move::Splat));
        assert_eq!((splat.background, splat.key), (palette::SPLAT, None));
        let kick = example_view(Example::Note(KickDrum));
        assert_eq!(
            (kick.text.as_str(), kick.key),
            ("Kick", Some(("J", palette::key(CardColor::Red))))
        );
        assert_eq!(example_view(Example::Rest(KickDrum)).text, "rest");
        assert_eq!(example_view(Example::Empty), CellView::empty());
    }

    #[test]
    fn the_echo_wisp_shows_where_its_echo_is_and_why() {
        let room = crypt_core::content::room_2();
        let mut c = Combat::with_draw_order(&room, vec![StickStrike], 30);
        assert_eq!(
            enemy_lines(&c, 1),
            "Echo Wisp  HP 7/7\nEcho 3 on 1, parry\nEchoes your first note"
        );
        c.place(0, 5).unwrap();
        assert!(enemy_lines(&c, 1).contains("Echo 3 on 6, parry"));
        assert_eq!(cell_view(&c, 6, false).text, "Wisp\nEcho 3");
    }
}
