/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:02:02.685770
+ Revised: 	2026/12/28 01:02:02.685770
*/

//! What the person has chosen, and what follows from it at once.

use bevy::prelude::*;
use bevy::ui::UiScale;
use bevy::window::{PrimaryWindow, WindowMode};
use bromar_storage::Settings;

/// The choices in use. Whoever starts the game keeps them on the disk.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Prefs(pub Settings);

/// The smallest screen on which panels have their full size.
const ROOM: Vec2 = Vec2::new(1360.0, 800.0);

pub fn build(app: &mut App) {
    app.init_resource::<Prefs>();
    app.add_systems(Update, (toggle_window, fit_window.run_if(resource_changed::<Prefs>)).chain());
    app.add_systems(PreUpdate, fit_panels);
}

/// F11 changes between a window and the whole screen, as in most programs.
fn toggle_window(keys: Res<ButtonInput<KeyCode>>, mut prefs: ResMut<Prefs>) {
    if keys.just_pressed(KeyCode::F11) {
        prefs.0.windowed = !prefs.0.windowed;
    }
}

fn fit_window(prefs: Res<Prefs>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let mode = window_mode(&prefs.0);
    for mut window in &mut windows {
        if window.mode != mode {
            window.mode = mode;
        }
    }
}

/// How the window opens.
#[must_use]
pub const fn window_mode(settings: &Settings) -> WindowMode {
    if settings.windowed {
        WindowMode::Windowed
    } else {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    }
}

/// Makes panels smaller on small screens, so that they never cover each other.
fn fit_panels(cameras: Query<&Camera, With<IsDefaultUiCamera>>, mut scale: ResMut<UiScale>) {
    let Some(screen) = cameras.iter().find_map(Camera::logical_viewport_size) else { return };
    let wanted = (screen / ROOM).min_element().clamp(0.6, 1.0);
    if (scale.0 - wanted).abs() > 0.001 {
        scale.0 = wanted;
    }
}
