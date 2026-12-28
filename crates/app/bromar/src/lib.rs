/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.346557
+ Revised: 	2026/12/28 12:11:17.705926
*/

//! Puts the game together: the only place that knows every part of it.

mod keeper;
mod licence;
mod upkeep;
mod window;

use bevy::app::{AppExit, PluginGroupBuilder};
use bevy::prelude::*;
use bromar_licence::Client;
use bromar_storage::Storage;
use bromar_ui_board::BoardPlugin;
use bromar_ui_screen::{Facts, ScreenPlugin};
use bromar_ui_shared::SharedPlugin;
use bromar_ui_sound::SoundPlugin;
use std::sync::Arc;

pub use bromar_ui_sound::Voice;
pub use licence::Licensing;
pub use upkeep::Renewer;
pub use window::answer_calls;

/// The version of the program.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The whole game on top of an engine, ready to run. Without a storage nothing is remembered.
pub fn game(
    engine: PluginGroupBuilder,
    storage: Option<Storage>,
    voice: Voice,
    client: Arc<Client>,
) -> App {
    let mut app = App::new();
    app.add_plugins(engine);
    let folder = storage.as_ref().map(|storage| storage.folder().to_owned());
    app.insert_resource(Facts { version: VERSION.to_owned(), folder });
    window::build(&mut app);
    keeper::open(&mut app, storage.clone());
    licence::open(&mut app, client);
    upkeep::open(&mut app, storage);
    let close = (keeper::close, licence::close, upkeep::close).chain();
    app.add_systems(Last, close.run_if(on_message::<AppExit>));
    app.add_plugins((SharedPlugin, BoardPlugin, ScreenPlugin, SoundPlugin(voice)));
    app
}
