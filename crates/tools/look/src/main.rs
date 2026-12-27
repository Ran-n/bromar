/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.400567
+ Revised: 	2026/12/27 21:30:49.400567
*/

//! Takes pictures of the running game without opening a window.
//!
//! `bromar-look <folder>` plays a short game and writes a picture of each kind of screen.

mod scenes;

use bevy::app::{AppExit, ScheduleRunnerPlugin};
use bevy::prelude::*;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bromar::game;
use std::time::Duration;

fn main() -> AppExit {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("usage: bromar-look <folder>");
        return AppExit::error();
    };
    let window = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..WindowPlugin::default()
    };
    let engine = DefaultPlugins
        .set(window)
        .disable::<WinitPlugin>()
        .add(ScheduleRunnerPlugin::run_loop(Duration::from_millis(16)));
    let mut app = game(engine, None);
    scenes::build(&mut app, folder.into());
    app.run()
}
