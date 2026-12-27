/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.512199
+ Revised: 	2026/12/27 21:49:22.162749
*/

//! Plays the whole game without a window or a graphics card.

mod mouse;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bromar::game;
use bromar_language::Language;
use bromar_rules::PactKind;
use bromar_storage::Storage;
use bromar_ui_shared::{Desk, Homes, Speech, Stage, WorldMap};
use bromar_world::RegionId;
use std::time::{Duration, Instant};

fn start(storage: Storage) -> App {
    start_with(storage, None)
}

/// A window that no system ever shows, because nothing here talks to the desktop.
fn unopened() -> Window {
    Window { resolution: (1920, 1080).into(), ..default() }
}

fn start_with(storage: Storage, window: Option<Window>) -> App {
    let unseen = WgpuSettings { backends: None, ..default() };
    let engine = DefaultPlugins
        .set(RenderPlugin { render_creation: unseen.into(), ..default() })
        .set(WindowPlugin {
            primary_window: window,
            exit_condition: ExitCondition::DontExit,
            ..default()
        })
        .disable::<WinitPlugin>();
    let mut app = game(engine, Some(storage));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn until(app: &mut App, wanted: Stage) {
    let since = Instant::now();
    while *app.world().resource::<State<Stage>>().get() != wanted {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(60), "it never gets to {wanted:?}");
    }
}

fn press(app: &mut App, key: KeyCode) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Enter,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

fn place(key: &str) -> RegionId {
    RegionId::all().find(|region| region.region().key == key).expect("a region of that name")
}

/// What is written on the screen.
fn texts(app: &mut App) -> Vec<String> {
    app.world_mut().query::<&Text>().iter(app.world()).map(|text| text.0.clone()).collect()
}

#[test]
fn a_game_begins_and_a_turn_takes_land() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    press(&mut app, KeyCode::Enter);
    until(&mut app, Stage::Orders);
    app.world_mut().resource_mut::<Desk>().click(place("gaul"));
    app.update();
    assert_eq!(app.world().resource::<Desk>().draft.marches.len(), 1);
    press(&mut app, KeyCode::Enter);
    until(&mut app, Stage::March);
    until(&mut app, Stage::Orders);
    assert!(app.world().resource::<Desk>().owns(place("gaul")));
    assert_eq!(app.world().resource::<Desk>().sight.turn, 2);
}

#[test]
fn every_text_follows_the_language_and_it_is_remembered() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    for (language, word) in [(Language::English, "Begin"), (Language::Galician, "Comezar")] {
        app.insert_resource(Speech(language));
        app.update();
        app.update();
        assert!(texts(&mut app).iter().any(|text| text == word), "{word} is missing");
    }
    let again = start(Storage::at(folder.path()));
    assert_eq!(again.world().resource::<Speech>().0, Language::Galician);
}

fn desk(app: &App) -> Desk {
    let homes = Homes { home: place("iberia"), rivals: 4 };
    Desk::new(app.world().resource::<WorldMap>().0.clone(), homes, 5)
}

#[test]
fn orders_never_spend_more_than_there_is() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut desk = desk(&start(Storage::at(folder.path())));
    let home = place("iberia");
    desk.recruit(home, 99);
    assert_eq!((desk.draft.recruits[&home], desk.purse()), (5, 0), "ten gold pay five");
    desk.build_castle(home);
    assert!(desk.draft.castles.is_empty());
    desk.recruit(home, -99);
    assert!(desk.draft.recruits.is_empty());

    desk.click(place("gaul"));
    assert_eq!(desk.march().map(|march| march.troops), Some(8));
    desk.send(3);
    desk.click(home);
    desk.click(place("maghreb"));
    assert_eq!(desk.march().map(|march| march.troops), Some(5));
    desk.send(0);
    assert_eq!(desk.draft.marches.len(), 1);
    desk.click(place("china"));
    assert_eq!(desk.chosen, Some(place("china")), "too far to march, so it is only looked at");
}

#[test]
fn a_march_against_a_partner_is_pointed_out() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut desk = desk(&start(Storage::at(folder.path())));
    let rival = bromar_rules::PlayerId(2);
    desk.table.game.lands[place("gaul").index()].owner = Some(rival);
    desk.partner = Some(rival);
    desk.propose(PactKind::Trade, bromar_rules::PlayerId(0));
    assert_eq!(desk.reply.expect("an answer").refusal, None);
    assert_eq!(desk.victim(place("gaul")), Some(rival));
    assert_eq!(desk.victim(place("maghreb")), None);
}
