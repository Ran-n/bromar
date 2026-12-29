/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.512199
+ Revised: 	2026/12/29 12:02:10.312027
*/

//! Plays the whole game without a window or a graphics card.

mod licence;
mod mouse;
mod realm;
mod saving;
mod sounds;
mod trial;
mod upkeep;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bromar::{Voice, game};
use bromar_language::Language;
use bromar_licence::Client;
use bromar_licence::test_support::Computer;
use bromar_rules::{Kind, PactKind};
use bromar_steward::{Plan, Shares, Work};
use bromar_storage::Storage;
use bromar_ui_shared::{Choice, Desk, Page, Prefs, Speech, Stage};
use bromar_world::{Atlas, RegionId, World};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn start(storage: Storage) -> App {
    start_with(storage, None)
}

/// A window that no system ever shows, because nothing here talks to the desktop.
fn unopened() -> Window {
    Window { resolution: (1920, 1080).into(), ..default() }
}

/// With a licence, as every test that is not about it.
fn start_with(storage: Storage, window: Option<Window>) -> App {
    start_on(&Computer::activated(), storage, window)
}

fn start_on(computer: &Computer, storage: Storage, window: Option<Window>) -> App {
    start_for(computer.client(), storage, window)
}

fn start_for(client: Arc<Client>, storage: Storage, window: Option<Window>) -> App {
    let unseen = WgpuSettings { backends: None, ..default() };
    let engine = DefaultPlugins
        .set(RenderPlugin { render_creation: unseen.into(), ..default() })
        .set(WindowPlugin {
            primary_window: window,
            exit_condition: ExitCondition::DontExit,
            ..default()
        })
        .disable::<WinitPlugin>();
    let mut app = game(engine, Some(storage), Voice::Silent, client);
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

fn begin(app: &mut App) {
    app.insert_resource(Page::NewGame);
    app.update();
    press(app, KeyCode::Enter);
    until(app, Stage::Orders);
}

fn place(key: &str) -> RegionId {
    World::Few.find(key).expect("a region of that name")
}

/// What is written on the screen.
fn texts(app: &mut App) -> Vec<String> {
    app.world_mut().query::<&Text>().iter(app.world()).map(|text| text.0.clone()).collect()
}

#[test]
fn a_game_begins_and_a_turn_takes_land() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    begin(&mut app);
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
    for (language, word) in [(Language::English, "New game"), (Language::Galician, "Partida nova")]
    {
        app.insert_resource(Speech(language));
        app.update();
        app.update();
        assert!(texts(&mut app).iter().any(|text| text == word), "{word} is missing");
    }
    drop(app);
    let again = start(Storage::at(folder.path()));
    assert_eq!(again.world().resource::<Speech>().0, Language::Galician);
}

/// A plan that orders nothing by itself.
fn by_hand() -> Plan {
    Plan { shares: Shares::NONE, work: Work::ByHand, forward: false, ..Plan::default() }
}

fn desk() -> Desk {
    let mut setup = Choice::default().0;
    setup.seed = 5;
    Desk::new(Atlas::of(World::Few), setup, by_hand())
}

#[test]
fn orders_never_spend_more_than_there_is() {
    let mut desk = desk();
    let home = place("iberia");
    desk.recruit((home, Kind::Foot), 99);
    assert_eq!((desk.draft.recruits[&home].count(), desk.purse()), (5, 0), "ten gold pay five");
    desk.build_castle(home);
    assert!(desk.draft.castles.is_empty());
    desk.recruit((home, Kind::Foot), -99);
    assert!(desk.draft.recruits.is_empty());

    desk.click(place("gaul"));
    assert_eq!(desk.march().map(|march| march.troops.count()), Some(8));
    desk.send(3);
    desk.click(home);
    desk.click(place("maghreb"));
    assert_eq!(desk.march().map(|march| march.troops.count()), Some(5));
    desk.send(0);
    assert_eq!(desk.draft.marches.len(), 1);
    desk.click(place("china"));
    assert_eq!(desk.chosen, Some(place("china")), "too far to march, so it is only looked at");
}

#[test]
fn a_march_against_a_partner_is_pointed_out() {
    let mut desk = desk();
    let rival = bromar_rules::PlayerId(2);
    desk.table.game.lands[place("gaul").index()].owner = Some(rival);
    desk.partner = Some(rival);
    desk.propose(PactKind::Trade, bromar_rules::PlayerId(0));
    assert_eq!(desk.reply.expect("an answer").refusal, None);
    assert_eq!(desk.victim(place("gaul")), Some(rival));
    assert_eq!(desk.victim(place("maghreb")), None);
    // Its price takes the gold of the recruits, and they come back with the peace.
    desk.recruit((place("iberia"), Kind::Foot), 2);
    let peaceful = desk.draft.clone();
    desk.click(place("iberia"));
    desk.click(place("gaul"));
    assert_eq!(desk.draft.marches.len(), 1);
    assert!(desk.draft.recruits.is_empty() && desk.purse() == 0);
    desk.send(0);
    assert_eq!(desk.draft, peaceful);
}

#[test]
fn orders_can_be_taken_back_one_by_one() {
    let mut desk = desk();
    let empty = desk.draft.clone();
    desk.recruit((place("iberia"), Kind::Foot), 2);
    let recruits = desk.draft.clone();
    desk.click(place("gaul"));
    desk.send(3);
    desk.undo();
    assert_eq!(desk.draft.marches[0].troops.count(), 8);
    desk.undo();
    assert_eq!(desk.draft, recruits);
    desk.undo();
    assert_eq!((&desk.draft, desk.can_undo()), (&empty, false));
}

#[test]
fn tab_goes_round_the_regions_that_wait() {
    let mut desk = desk();
    let gaul = place("gaul");
    desk.table.game.lands[gaul.index()].owner = Some(bromar_rules::PlayerId(0));
    desk.sight = desk.table.sight();
    let mut seen = Vec::new();
    for _ in 0..3 {
        desk.next_waiting();
        seen.push(desk.chosen);
    }
    assert_eq!(seen, [Some(gaul), Some(place("iberia")), Some(gaul)]);
}

#[test]
fn a_turn_ends_by_itself_when_time_is_up() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    app.world_mut().resource_mut::<Choice>().0.clock = Some(1);
    app.world_mut().resource_mut::<Prefs>().0.hurry = true;
    begin(&mut app);
    until(&mut app, Stage::March);
    assert_eq!(app.world().resource::<Desk>().sight.turn, 2);
}

#[test]
fn escape_lets_go_and_then_opens_the_menu() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    begin(&mut app);
    let mut seen = Vec::new();
    for _ in 0..3 {
        press(&mut app, KeyCode::Escape);
        seen.push((*app.world().resource::<Page>(), app.world().resource::<Desk>().chosen));
    }
    assert_eq!(seen, [(Page::Table, None), (Page::Pause, None), (Page::Table, None)]);
    app.insert_resource(Page::Settings);
    press(&mut app, KeyCode::Enter);
    let stage = *app.world().resource::<State<Stage>>().get();
    assert_eq!(stage, Stage::Orders, "a turn does not end behind an open page");
}

#[test]
fn every_page_opens_in_every_look_and_language() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    let pages = [Page::NewGame, Page::Games, Page::Help, Page::Settings, Page::About, Page::Pause];
    for in_game in [false, true] {
        if in_game {
            begin(&mut app);
        }
        for (page, look) in pages.iter().flat_map(|p| bromar_storage::Look::ALL.map(|l| (*p, l))) {
            for language in Language::ALL {
                app.insert_resource(Speech(language));
                app.world_mut().resource_mut::<Prefs>().0.look = look;
                app.insert_resource(page);
                app.update();
                app.update();
            }
            let empty = page == Page::Pause && !in_game;
            assert!(empty || texts(&mut app).len() > 3, "{page:?} shows nothing");
        }
    }
}
