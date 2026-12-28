/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.400567
+ Revised: 	2026/12/28 16:01:08.323834
*/

//! Takes pictures of the running game without opening a window.
//!
//! `bromar-look <folder> [word]` plays a short game and writes a picture of each kind of screen, or
//! only of those whose name holds the word. With `fine` as a third word the pictures are those of a
//! screen with twice as many dots each way.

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
        eprintln!("usage: bromar-look <folder> [word] [fine]");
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
    let density = if std::env::args().nth(3).is_some_and(|word| word == "fine") { 2 } else { 1 };
    scenes::build(&mut app, folder.into(), (&only, density));
    app.run()
}
