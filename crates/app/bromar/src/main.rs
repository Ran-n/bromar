/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.453812
+ Revised: 	2026/12/28 12:11:17.767363
*/

//! Starts the game.
//!
//! `--version` prints the version. To try the program without touching the person's own games,
//! `--data <folder>` keeps everything, the licence too, in another folder and `--silent` plays no sound.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::PresentMode;
use bromar::{VERSION, Voice, answer_calls, game};
use bromar_licence::client;
use bromar_storage::Storage;
use bromar_ui_shared::prefs::window_mode;
use bromar_updater::run_helper;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

/// How long a copy waits for another one that is closing, as one does to start an update.
const PATIENCE: Duration = Duration::from_secs(12);

/// What the program was started with.
#[derive(Default)]
struct Wishes {
    data: Option<PathBuf>,
    silent: bool,
}

fn wishes() -> Wishes {
    let mut wishes = Wishes::default();
    let mut words = std::env::args_os().skip(1);
    while let Some(word) = words.next() {
        match word.to_str() {
            Some("--data") => wishes.data = words.next().map(PathBuf::from),
            Some("--silent") => wishes.silent = true,
            _ => {}
        }
    }
    wishes
}

fn main() -> ExitCode {
    // An administrator's part of an update: nothing of this person's may be opened before it.
    if let Some(code) = run_helper(std::env::args_os().skip(1)) {
        return code;
    }
    if std::env::args().any(|word| word == "--version") {
        println!("Bromar {VERSION}");
        return ExitCode::SUCCESS;
    }
    let wishes = wishes();
    let storage = match &wishes.data {
        Some(folder) => Some(Storage::at(folder)),
        None => Storage::of_this_user(),
    };
    let claim = storage.as_ref().map(|storage| storage.claim(PATIENCE));
    if let Some(None) = claim {
        // The copy that is open comes to the front.
        return ExitCode::SUCCESS;
    }
    let settings = storage.as_ref().map(Storage::settings).unwrap_or_default();
    let window = Window {
        title: "Bromar".to_owned(),
        mode: window_mode(&settings),
        resolution: (1360, 800).into(),
        visible: false,
        present_mode: PresentMode::AutoVsync,
        ..Window::default()
    };
    let window = WindowPlugin { primary_window: Some(window), ..WindowPlugin::default() };
    let voice = if wishes.silent { Voice::Silent } else { Voice::Loud };
    let client = client(wishes.data.as_deref());
    let mut app = game(DefaultPlugins.set(window), storage, voice, client);
    if let Some(claim) = claim.flatten() {
        answer_calls(&mut app, claim);
    }
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
