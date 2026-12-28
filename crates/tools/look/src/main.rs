/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.400567
+ Revised: 	2026/12/28 12:11:18.228282
*/

//! Takes pictures of the running game without opening a window.
//!
//! `bromar-look <folder> [word]` plays a short game and writes a picture of each kind of screen, or
//! only of those whose name holds the word.

mod scenes;

use bevy::app::{AppExit, ScheduleRunnerPlugin};
use bevy::prelude::*;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bromar::{Voice, game};
use bromar_licence::test_support::Computer;
use std::time::Duration;

fn main() -> AppExit {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("usage: bromar-look <folder> [word]");
        return AppExit::error();
    };
    if let Err(error) = std::fs::create_dir_all(&folder) {
        eprintln!("the folder {folder} can't be made: {error}");
        return AppExit::error();
    }
    let window = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..WindowPlugin::default()
    };
    let engine = DefaultPlugins
        .set(window)
        .disable::<WinitPlugin>()
        .add(ScheduleRunnerPlugin::run_loop(Duration::from_millis(16)));
    let only = std::env::args().nth(2).unwrap_or_default();
    let mut app = game(engine, None, Voice::Silent, Computer::activated().client());
    scenes::build(&mut app, folder.into(), &only);
    app.run()
}
