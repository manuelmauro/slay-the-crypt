//! Shared UI helpers and colours (render-with-bevy-ui).

use bevy::prelude::*;

pub mod palette {
    use bevy::prelude::Color;

    pub const BACKGROUND: Color = Color::srgb(0.055, 0.05, 0.075);
    pub const PANEL: Color = Color::srgb(0.09, 0.085, 0.12);
    pub const TILE: Color = Color::srgb(0.13, 0.12, 0.16);
    pub const TILE_EDGE: Color = Color::srgb(0.2, 0.19, 0.24);
    pub const FLASH: Color = Color::srgb(0.6, 0.12, 0.12);
    pub const WARNING: Color = Color::srgb(0.75, 0.1, 0.12);
    pub const CARD: Color = Color::srgb(0.16, 0.14, 0.2);
    pub const CARD_DIM: Color = Color::srgb(0.1, 0.09, 0.12);
    pub const DIM: Color = Color::srgb(0.25, 0.24, 0.3);
    pub const TEXT: Color = Color::srgb(0.9, 0.88, 0.84);
    pub const SUBTLE: Color = Color::srgb(0.65, 0.63, 0.62);
    pub const GOLD: Color = Color::srgb(0.95, 0.78, 0.25);
    pub const HP: Color = Color::srgb(0.92, 0.32, 0.32);
    pub const BLOCK: Color = Color::srgb(0.4, 0.78, 0.92);
    pub const GROOVE: Color = Color::srgb(0.72, 0.45, 0.95);
    pub const OPEN: Color = Color::srgb(0.14, 0.28, 0.16);
    pub const SPLAT: Color = Color::srgb(0.42, 0.18, 0.5);
    pub const PARRY: Color = Color::srgb(1.0, 0.45, 0.35);
    /// Each card key's own colour, D, F, J and K (combat FR-022).
    pub const KEYS: [Color; 4] = [
        Color::srgb(0.98, 0.62, 0.22),
        Color::srgb(0.45, 0.85, 0.4),
        Color::srgb(0.38, 0.68, 1.0),
        Color::srgb(0.95, 0.45, 0.85),
    ];
}

/// A full-window column with the game's background.
pub fn screen() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(palette::BACKGROUND),
    )
}

/// A full-window column with centred content.
pub fn centred_screen() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(14.0),
            ..default()
        },
        BackgroundColor(palette::BACKGROUND),
    )
}

pub fn text(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}
