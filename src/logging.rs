//! Detailed logging with `tracing`, to the terminal and to
//! `logs/slay-the-crypt.log`, so a play session can be read back afterwards.
//! `RUST_LOG` overrides the default filter, as Bevy's `LogPlugin` allows. In
//! the browser there is no file: logs go to the browser console.

use bevy::log::{BoxedLayer, Level, LogPlugin};
use bevy::prelude::*;
use bevy::window::WindowFocused;

use crate::run::AppState;

/// Where a session's log goes. It is replaced on every launch.
#[cfg(not(target_arch = "wasm32"))]
pub const LOG_FILE: &str = "logs/slay-the-crypt.log";

/// The game's own events at debug level; engine noise at warnings only.
const FILTER: &str = "wgpu=error,naga=warn,bevy_render=warn,bevy_winit=warn,\
                      slay_the_crypt=debug,crypt_core=debug";

pub fn plugin() -> LogPlugin {
    LogPlugin {
        filter: FILTER.into(),
        level: Level::INFO,
        custom_layer: file_layer,
        ..default()
    }
}

/// Writes the same events, without colours, to `LOG_FILE`.
#[cfg(not(target_arch = "wasm32"))]
fn file_layer(_app: &mut App) -> Option<BoxedLayer> {
    use bevy::log::tracing_subscriber::{self, Layer};
    use std::fs::{self, File};
    use std::sync::Mutex;

    fs::create_dir_all("logs").ok()?;
    let file = File::create(LOG_FILE).ok()?;
    Some(
        tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .boxed(),
    )
}

#[cfg(target_arch = "wasm32")]
fn file_layer(_app: &mut App) -> Option<BoxedLayer> {
    None
}

/// Logs what the rest of the game does not: screens and window focus.
pub struct DiagnosticsPlugin;

impl Plugin for DiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (log_state, log_focus));
    }
}

fn log_state(state: Res<State<AppState>>) {
    if state.is_changed() {
        info!(target: "slay_the_crypt::state", "screen: {:?}", state.get());
    }
}

fn log_focus(mut focus: MessageReader<WindowFocused>) {
    for f in focus.read() {
        if f.focused {
            info!(target: "slay_the_crypt::window", "window focused");
        } else {
            warn!(target: "slay_the_crypt::window", "window lost focus");
        }
    }
}
