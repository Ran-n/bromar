/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.453812
+ Revised: 	2026/12/27 21:30:47.453812
*/

//! Starts the game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowMode};
use bromar::game;
use bromar_storage::Storage;

fn main() -> AppExit {
    let window = Window {
        title: "Bromar".to_owned(),
        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        present_mode: PresentMode::AutoVsync,
        ..Window::default()
    };
    let window = WindowPlugin { primary_window: Some(window), ..WindowPlugin::default() };
    game(DefaultPlugins.set(window), Storage::of_this_user()).run()
}
