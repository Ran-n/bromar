/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.346557
+ Revised: 	2026/12/27 21:30:47.346557
*/

//! Puts the game together: the only place that knows every part of it.

use bevy::app::{AppExit, PluginGroupBuilder};
use bevy::prelude::*;
use bromar_language::Language;
use bromar_storage::Storage;
use bromar_ui_board::BoardPlugin;
use bromar_ui_screen::{Quit, ScreenPlugin};
use bromar_ui_shared::{SharedPlugin, Speech};

/// Where choices are kept. Without a place nothing is written.
#[derive(Resource)]
struct Keeper(Option<Storage>);

/// The whole game on top of an engine, ready to run.
pub fn game(engine: PluginGroupBuilder, storage: Option<Storage>) -> App {
    let code = storage.as_ref().map(Storage::language).unwrap_or_default();
    let mut app = App::new();
    app.add_plugins(engine);
    app.insert_resource(Speech(Language::from_code(&code)));
    app.insert_resource(Keeper(storage));
    app.add_plugins((SharedPlugin, BoardPlugin, ScreenPlugin));
    app.add_systems(Update, remember.run_if(resource_changed::<Speech>));
    app.add_systems(Last, quit.run_if(on_message::<Quit>));
    app
}

fn remember(speech: Res<Speech>, keeper: Res<Keeper>) {
    if speech.is_added() {
        return;
    }
    let kept = keeper.0.as_ref().map(|storage| storage.remember_language(speech.0.code()));
    if let Some(Err(error)) = kept {
        warn!("the language could not be remembered: {error}");
    }
}

fn quit(mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}
