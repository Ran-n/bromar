/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:40:04.562250
+ Revised: 	2026/12/28 18:44:20.958079
*/

//! What can be done with and without a licence. The licence server lives in memory.

use crate::mouse::{click, text};
use crate::{begin, place, press, start_on, texts, unopened, until};
use bevy::app::AppExit;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bromar::Licensing;
use bromar_language::Language;
use bromar_licence::test_support::{Computer, KEY, Mode};
use bromar_licence::{Day, Notice, Outcome};
use bromar_storage::{Settings, Storage};
use bromar_ui_shared::licence::Unlock;
use bromar_ui_shared::shelf::{Ask, Shelf};
use bromar_ui_shared::{Choice, Desk, Lock, Page, Permit, Speech, Stage};
use std::time::{Duration, Instant};

/// A folder with the choices of somebody who reads English.
pub fn folder() -> (tempfile::TempDir, Storage) {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let language = Some("en".to_owned());
    let settings = Settings { language, hurry: true, ..Settings::default() };
    storage.remember(&settings).expect("room on the disk");
    (folder, storage)
}

fn open(computer: &Computer, storage: &Storage) -> App {
    let mut app = start_on(computer, storage.clone(), Some(unopened()));
    (0..4).for_each(|_| app.update());
    app
}

pub fn page(app: &App) -> Page {
    *app.world().resource::<Page>()
}

pub fn locked(app: &App) -> bool {
    app.world().resource::<Lock>().0
}

pub fn says(app: &mut App, words: &str) -> bool {
    texts(app).iter().any(|text| text.contains(words))
}

pub fn wait_for(app: &mut App, what: impl Fn(&App) -> bool) {
    let since = Instant::now();
    while !what(app) {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(20), "it never comes");
    }
    app.update();
}

pub fn answered(app: &mut App) {
    wait_for(app, |app| !app.world().resource::<Permit>().busy);
}

/// Types in the window, as a keyboard does.
pub fn write(app: &mut App, words: &str) {
    let mut windows = app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(app.world()).expect("a window");
    for letter in words.chars() {
        let letter = letter.to_string();
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::F24,
                logical_key: Key::Character(letter.as_str().into()),
                state,
                text: Some(letter.as_str().into()),
                repeat: false,
                window,
            });
            app.update();
        }
    }
    app.update();
}

fn turn(app: &mut App) {
    press(app, KeyCode::Enter);
    until(app, Stage::March);
    until(app, Stage::Orders);
    app.update();
}

#[test]
fn without_a_key_nothing_of_the_game_is_in_reach() {
    let computer = Computer::activated();
    let (_folder, storage) = folder();
    let mut app = open(&computer, &storage);
    begin(&mut app);
    turn(&mut app);
    app.world_mut().write_message(AppExit::Success);
    app.update();

    // The same games on a computer without a licence.
    let computer = Computer::new();
    let mut app = open(&computer, &storage);
    assert_eq!((locked(&app), page(&app)), (true, Page::Licence));
    assert!(says(&mut app, "Bromar needs a licence key"));
    assert!(!texts(&mut app).iter().any(|text| text == "New game" || text == "Continue"));
    let id = app.world().resource::<Shelf>().unfinished().expect("the game").id;
    app.world_mut().write_message(Ask::Open(id));
    for key in [KeyCode::Escape, KeyCode::Enter, KeyCode::Tab] {
        press(&mut app, key);
    }
    click(&mut app, Vec2::new(300.0, 500.0));
    assert!(app.world().get_resource::<Desk>().is_none(), "no game begins or opens");
    assert_eq!((page(&app), computer.server.calls()), (Page::Licence, 0));

    write(&mut app, KEY);
    press(&mut app, KeyCode::Enter);
    answered(&mut app);
    assert_eq!((locked(&app), page(&app)), (false, Page::Table));
    app.world_mut().write_message(Ask::Open(id));
    until(&mut app, Stage::Orders);
    turn(&mut app);
    assert_eq!(app.world().resource::<Desk>().sight.turn, 3, "the saved game goes on");
}

#[test]
fn a_key_is_typed_in_any_way_and_activated_with_a_click() {
    let computer = Computer::new();
    let (_folder, storage) = folder();
    let mut app = open(&computer, &storage);
    write(&mut app, "brn-79yn_44");
    assert_eq!(field(&mut app), "BRN-79YN44", "small letters and strange signs are put right");
    let button = text(&mut app, "Activate");
    click(&mut app, button);
    answered(&mut app);
    assert!(says(&mut app, "That isn't a Bromar licence key"));
    assert_eq!(computer.server.calls(), 0, "a malformed key is not sent");
    assert!(field(&mut app) == "BRN-79YN44", "what was typed is still there");

    write(&mut app, "xqw025377z");
    let button = text(&mut app, "Activate");
    click(&mut app, button);
    answered(&mut app);
    assert!(!locked(&app));
    assert!(texts(&mut app).iter().any(|text| text == "New game"));
}

fn field(app: &mut App) -> String {
    let mut fields = app.world_mut().query::<&bevy::text::EditableText>();
    fields.single(app.world()).expect("one field").value().to_string()
}

#[test]
fn a_licence_that_stops_locks_a_running_game_and_a_check_opens_it() {
    let computer = Computer::activated();
    let (_folder, storage) = folder();
    let mut app = open(&computer, &storage);
    app.world_mut().resource_mut::<Choice>().0.clock = Some(45);
    begin(&mut app);
    app.world_mut().resource_mut::<Desk>().recruit((place("iberia"), bromar_rules::Kind::Foot), 2);
    let draft = app.world().resource::<Desk>().draft.clone();
    app.insert_resource(Page::Help);
    let turn = app.world().resource::<Desk>().sight.turn;
    computer.server.set(Mode::Offline);
    computer.wait(31);
    wait_for(&mut app, locked);
    assert_eq!(page(&app), Page::Licence);
    assert!(says(&mut app, "needs to confirm its licence online"));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.world().resource::<Desk>().sight.turn, turn, "no turn is played");

    // The settings stay in reach, and the way back leads to the licence.
    app.insert_resource(Page::Settings);
    (0..2).for_each(|_| app.update());
    assert_eq!(page(&app), Page::Settings);
    press(&mut app, KeyCode::Escape);
    assert_eq!(page(&app), Page::Licence);

    let button = text(&mut app, "Check now");
    click(&mut app, button);
    answered(&mut app);
    assert!(locked(&app) && says(&mut app, "couldn't be confirmed"));
    computer.server.set(Mode::Normal);
    app.world_mut().write_message(Unlock::Check);
    wait_for(&mut app, |app| !locked(app));
    assert_eq!(page(&app), Page::Table);
    assert_eq!(app.world().resource::<Desk>().draft, draft, "the orders are still there");
}

#[test]
fn a_cancelled_licence_locks_and_says_so() {
    let computer = Computer::activated();
    computer.server.set(Mode::Refuse("licence_revoked", 403));
    computer.client().check().expect("an answer");
    let (_folder, storage) = folder();
    let mut app = open(&computer, &storage);
    assert!(locked(&app));
    assert!(says(&mut app, "This licence was cancelled"));
    assert!(!texts(&mut app).iter().any(|text| text == "Check now"), "a check cannot help");
}

/// The game with a licence that says something, without the client that would correct it.
pub fn quiet(status: Outcome, said: Option<Notice>) -> App {
    let (_folder, storage) = folder();
    let mut app = open(&Computer::new(), &storage);
    app.world_mut().remove_resource::<Licensing>();
    let mut permit = app.world_mut().resource_mut::<Permit>();
    (permit.status, permit.said) = (status, said);
    (0..3).for_each(|_| app.update());
    app
}

#[test]
fn every_message_is_written_in_every_language() {
    let day = Day { year: 2027, month: 3, day: 5 };
    let notices = [
        Notice::AskForKey,
        Notice::InvalidKey,
        Notice::InUseElsewhere,
        Notice::Revoked,
        Notice::Ended(None),
        Notice::Ended(Some(day)),
        Notice::Withdrawn,
        Notice::NeedsInternet,
        Notice::Wait { minutes: 3 },
        Notice::Unreachable,
        Notice::NotConfirmed,
        Notice::NotSaved,
        Notice::TrialNotStarted,
        Notice::TrialEnded,
        Notice::NoTrialHere,
    ];
    let mut seen = std::collections::HashSet::new();
    let mut app = quiet(Outcome::NeedsActivation, None);
    for (notice, language) in notices.iter().flat_map(|n| Language::ALL.map(|l| (*n, l))) {
        app.insert_resource(Speech(language));
        app.world_mut().resource_mut::<Permit>().said = Some(notice);
        app.update();
        app.update();
        let all = texts(&mut app).join("\n");
        assert!(!all.contains("{}"), "{all}");
        assert!(seen.insert(all), "{notice:?} says the same as another one");
    }
    assert!(seen.iter().any(|all| all.contains("rematou o 5 de marzo de 2027")));
    assert!(seen.iter().any(|all| all.contains("ended on 5 March 2027")));
}

#[test]
fn a_locked_copy_can_still_update() {
    use bromar_ui_shared::upkeep::{Renew, Upkeep};
    #[derive(Resource, Default)]
    struct Asked(Vec<Renew>);
    let mut app = quiet(Outcome::Revoked, None);
    app.world_mut().remove_resource::<bromar::Renewer>();
    app.init_resource::<Asked>().add_systems(
        Last,
        |mut renew: MessageReader<Renew>, mut asked: ResMut<Asked>| {
            asked.0.extend(renew.read().cloned());
        },
    );
    let version = bromar_updater::Version::new(9, 1, 0);
    app.world_mut().resource_mut::<Upkeep>().state =
        bromar_updater::State::Available { version, page: String::new(), hidden: false };
    (0..2).for_each(|_| app.update());
    let button = text(&mut app, "Update and restart");
    click(&mut app, button);
    assert!(app.world().resource::<Asked>().0 == [Renew::Install]);
}

#[test]
fn the_settings_tell_how_long_it_works_offline() {
    let computer = Computer::activated();
    let (_folder, storage) = folder();
    let mut app = open(&computer, &storage);
    app.insert_resource(Page::Settings);
    (0..2).for_each(|_| app.update());
    assert!(says(&mut app, "Active · permanent") && says(&mut app, "Works without internet until"));

    let soon = bromar_licence::Timestamp::now() + Duration::from_secs(4 * 24 * 3600);
    let status =
        Outcome::Licensed { licence_expires_at: Some(soon), offline_until: soon, test: true };
    let mut app = quiet(status, None);
    app.insert_resource(Page::Settings);
    (0..2).for_each(|_| app.update());
    assert!(says(&mut app, "Test licence · ends on"));
    assert!(says(&mut app, "Connect to the internet before"));
}
