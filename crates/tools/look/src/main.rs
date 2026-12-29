/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.400567
+ Revised: 	2026/12/29 11:17:41.281776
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
        eprintln!("usage: bromar-look <folder> [word] [fine|small]");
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
    let screen = match std::env::args().nth(3).as_deref() {
        Some("fine") => scenes::Screen { width: 3840, height: 2160, scale: 2.0 },
        Some("small") => scenes::Screen { width: 1360, height: 800, scale: 1.0 },
        _ => scenes::Screen { width: 1920, height: 1080, scale: 1.0 },
    };
    scenes::build(&mut app, folder.into(), (&only, screen));
    app.run()
}
