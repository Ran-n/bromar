/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:04.618440
+ Revised: 	2026/12/28 12:11:17.889889
*/

//! What the screen says about newer versions. This program was built from source, so nothing here
//! asks the network.

use crate::{start, texts};
use bevy::app::AppExit;
use bevy::prelude::*;
use bromar_language::Language;
use bromar_storage::{Settings, Storage};
use bromar_ui_shared::upkeep::{Fetched, Upkeep};
use bromar_ui_shared::{Page, Speech};
use bromar_updater::{Progress, Stage, State, Version};

/// The game with an updater that says something, until the updater itself has its turn again.
fn say(app: &mut App, state: State) -> Vec<String> {
    let mut upkeep = app.world_mut().resource_mut::<Upkeep>();
    upkeep.arrived = None;
    upkeep.state = state;
    app.update();
    texts(app)
}

/// Takes the real updater away, so that it does not speak in between.
fn quiet(storage: Storage) -> App {
    let mut app = start(storage);
    app.insert_resource(Speech(Language::English));
    app.world_mut().remove_resource::<bromar::Renewer>();
    app
}

#[test]
fn an_offer_and_its_download_are_told() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = quiet(Storage::at(folder.path()));
    let version = Version::new(9, 1, 0);
    let page = String::new();
    let offer = State::Available { version: version.clone(), page: page.clone(), hidden: false };
    let told = say(&mut app, offer);
    for words in ["Bromar 9.1.0 is available.", "Update and restart", "Skip this version"] {
        assert!(told.iter().any(|text| text == words), "{words} is missing");
    }
    let hidden = State::Available { version: version.clone(), page, hidden: true };
    assert!(!say(&mut app, hidden).iter().any(|text| text.contains("9.1.0")));

    say(&mut app, State::Downloading { version, progress: None, stage: Stage::Fetching });
    app.insert_resource(Fetched(Some(Progress::Percent(42))));
    app.update();
    app.update();
    let told = texts(&mut app);
    assert!(told.iter().any(|text| text == "Downloading Bromar 9.1.0… 42 %"), "{told:?}");
}

#[test]
fn a_copy_built_from_source_says_so_and_offers_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = quiet(Storage::at(folder.path()));
    app.insert_resource(Page::Settings);
    app.update();
    app.update();
    let told = texts(&mut app);
    assert!(told.iter().any(|text| text.contains("built from source")));
    assert!(!told.iter().any(|text| text == "Only when I ask"));
}

#[test]
fn the_first_run_of_a_newer_version_says_so_once() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let mut settings = Settings::default();
    settings.updates.last_run = Some("0.0.1".to_owned());
    storage.remember(&settings).expect("room on the disk");
    for wanted in [true, false] {
        let mut app = start(storage.clone());
        app.update();
        assert_eq!(app.world().resource::<Upkeep>().arrived.is_some(), wanted);
        app.world_mut().write_message(AppExit::Success);
        app.update();
    }
}
