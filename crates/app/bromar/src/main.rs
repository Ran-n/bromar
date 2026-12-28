/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.453812
+ Revised: 	2026/12/28 20:08:17.936364
*/

//! Starts the game.
//!
//! `--version` prints the version. To try the program without touching the person's own games,
//! `--data <folder>` keeps everything, the licence too, in another folder and `--silent` plays no sound.
//! `--no-trial` asks for a key at once: a computer gets only one trial, and trying the program must
//! not use it up.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::PresentMode;
use bromar::{VERSION, Voice, answer_calls, game};
use bromar_licence::{client, config, is_virtual_machine};
use bromar_storage::Storage;
use bromar_ui_shared::Permit;
use bromar_ui_shared::prefs::window_mode;
use bromar_updater::run_helper;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

/// How long a copy waits for another one that is closing, as one does to start an update.
const PATIENCE: Duration = Duration::from_secs(12);

/// What the program was started with.
#[derive(Default)]
struct Wishes {
    data: Option<PathBuf>,
    silent: bool,
    no_trial: bool,
}

fn wishes() -> Wishes {
    let mut wishes = Wishes::default();
    let mut words = std::env::args_os().skip(1);
    while let Some(word) = words.next() {
        match word.to_str() {
            Some("--data") => wishes.data = words.next().map(PathBuf::from),
            Some("--silent") => wishes.silent = true,
            Some("--no-trial") => wishes.no_trial = true,
            _ => {}
        }
    }
    wishes
}

/// Where games are kept. It knows where the program is, because the installer leaves a note there.
fn storage(wishes: &Wishes) -> Option<Storage> {
    let storage = match &wishes.data {
        Some(folder) => Storage::at(folder),
        None => Storage::of_this_user()?,
    };
    let program = std::env::current_exe().ok();
    Some(match program.as_deref().and_then(Path::parent) {
        Some(program) => storage.installed_in(program),
        None => storage,
    })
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
    let storage = storage(&wishes);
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
    let config = if wishes.no_trial { config() } else { config().with_trial() };
    let client = client(config, wishes.data.as_deref());
    let mut app = game(DefaultPlugins.set(window), storage, voice, client);
    app.world_mut().resource_mut::<Permit>().virtual_machine =
        !wishes.no_trial && is_virtual_machine();
    if let Some(claim) = claim.flatten() {
        answer_calls(&mut app, claim);
    }
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
