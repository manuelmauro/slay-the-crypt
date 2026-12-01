//! slay-the-crypt: the rhythm deckbuilder demo (docs/prd/demo.md).

mod art;
mod audio;
mod calibration_screen;
mod conductor;
mod display;
mod guide_screen;
mod hud;
mod input;
mod logging;
mod menus;
mod run;
mod sfx;
mod ui;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Slay the Crypt".into(),
                        resolution: WindowResolution::new(1280, 720),
                        // judge-input-at-frame-time: no frame-rate cap.
                        present_mode: PresentMode::AutoNoVsync,
                        // In the browser: draw into the page's canvas, fill
                        // it, and keep arrow keys and Space from scrolling.
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(logging::plugin()),
        )
        .insert_resource(ClearColor(ui::palette::BACKGROUND))
        .add_plugins((
            conductor::ConductorPlugin,
            run::RunPlugin,
            art::ArtPlugin,
            audio::SynthPlugin,
            hud::HudPlugin,
            menus::MenuPlugin,
            display::DisplayPlugin,
            guide_screen::GuidePlugin,
            calibration_screen::CalibrationPlugin,
            logging::DiagnosticsPlugin,
        ))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .run();
}
