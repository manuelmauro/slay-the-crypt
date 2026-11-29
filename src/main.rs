//! slay-the-crypt: the rhythm deckbuilder demo (docs/prd/demo.md).

mod art;
mod audio;
mod calibration_screen;
mod conductor;
mod hud;
mod menus;
mod run;
mod ui;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Slay the Crypt".into(),
                resolution: WindowResolution::new(1280, 720),
                // judge-input-at-frame-time: no frame-rate cap.
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(ui::palette::BACKGROUND))
        .add_plugins((
            conductor::ConductorPlugin,
            run::RunPlugin,
            art::ArtPlugin,
            audio::SynthPlugin,
            hud::HudPlugin,
            menus::MenuPlugin,
            calibration_screen::CalibrationPlugin,
        ))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .run();
}
