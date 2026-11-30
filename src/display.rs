//! Windowed or fullscreen, and the screens scaled to fit (demo FR-011).

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode, WindowResized};

/// The size every screen is laid out for.
pub const LAYOUT: Vec2 = Vec2::new(1280.0, 720.0);

pub struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (toggle_on_f11, fit_ui));
    }
}

/// The UI scale that fits the layout into a window of `size`, uniformly.
pub fn scale_for(size: Vec2) -> f32 {
    if size.x <= 0.0 || size.y <= 0.0 {
        return 1.0;
    }
    (size.x / LAYOUT.x).min(size.y / LAYOUT.y)
}

/// The other mode: fullscreen on the window's display, or back to a window.
pub fn toggled(mode: WindowMode) -> WindowMode {
    match mode {
        WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        _ => WindowMode::Windowed,
    }
}

/// How the title screen names the mode.
pub fn mode_name(mode: WindowMode) -> &'static str {
    match mode {
        WindowMode::Windowed => "Window",
        _ => "Fullscreen",
    }
}

/// Switches the primary window's mode.
pub fn toggle(window: &mut Window) {
    window.mode = toggled(window.mode);
}

fn toggle_on_f11(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::F11)
        && let Ok(mut window) = window.single_mut()
    {
        toggle(&mut window);
    }
}

fn fit_ui(
    mut resized: MessageReader<WindowResized>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
) {
    if resized.read().last().is_none() && !scale.is_added() {
        return;
    }
    if let Ok(window) = window.single() {
        let fit = scale_for(Vec2::new(window.width(), window.height()));
        if scale.0 != fit {
            scale.0 = fit;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_scales_uniformly_to_fit() {
        assert_eq!(scale_for(LAYOUT), 1.0);
        assert_eq!(scale_for(Vec2::new(1920.0, 1080.0)), 1.5);
        assert_eq!(
            scale_for(Vec2::new(1440.0, 900.0)),
            1.125,
            "a 16:10 display"
        );
        assert_eq!(scale_for(Vec2::new(2560.0, 1080.0)), 1.5, "an ultrawide");
        assert_eq!(scale_for(Vec2::new(640.0, 720.0)), 0.5);
        assert_eq!(scale_for(Vec2::ZERO), 1.0, "a minimised window");
    }

    #[test]
    fn the_mode_switches_between_window_and_fullscreen() {
        let full = toggled(WindowMode::Windowed);
        assert_eq!(
            full,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        assert_eq!(toggled(full), WindowMode::Windowed);
        assert_eq!(mode_name(WindowMode::Windowed), "Window");
        assert_eq!(mode_name(full), "Fullscreen");
    }
}
