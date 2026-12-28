/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:48:17.569119
+ Revised: 	2026/12/28 19:58:47.506955
*/

//! The trial: the whole game without a key, for as long as the product allows.

use crate::licence::{answered, folder, locked, page, quiet, says, wait_for, write};
use crate::mouse::{click, text};
use crate::{begin, place, start_for, texts, unopened};
use bevy::prelude::*;
use bromar::Licensing;
use bromar_licence::test_support::{Computer, KEY, Mode};
use bromar_licence::{Client, Outcome};
use bromar_storage::Storage;
use bromar_ui_shared::licence::TrialNews;
use bromar_ui_shared::{Desk, Page, Permit};
use std::sync::Arc;
use std::time::Duration;

const HOUR: Duration = Duration::from_secs(3600);

fn open(client: &Arc<Client>, storage: &Storage) -> App {
    let mut app = start_for(client.clone(), storage.clone(), Some(unopened()));
    (0..4).for_each(|_| app.update());
    app
}

/// Lets time pass with the game open.
fn play(client: &Client, minutes: u64) {
    for _ in 0..minutes / 2 {
        client.count_trial(Duration::from_secs(120)).expect("room in memory");
    }
}

fn told(app: &App, news: TrialNews) -> bool {
    app.world().resource::<Permit>().trial_news == news
}

fn press(app: &mut App, words: &str) {
    let button = text(app, words);
    click(app, button);
}

#[test]
fn it_starts_by_itself_or_says_what_is_missing() {
    let computer = Computer::that_tries(Some(HOUR));
    computer.server.set(Mode::Offline);
    let (_folder, storage) = folder();
    let mut app = open(&computer.client(), &storage);
    assert!(locked(&app) && says(&mut app, "Starting the trial"));
    assert!(!says(&mut app, "Enter your licence key"), "nobody is asked for a key meanwhile");

    wait_for(&mut app, |app| !told(app, TrialNews::Starting));
    assert!(says(&mut app, "Connect to the internet to start the trial"));
    press(&mut app, "Try again");
    answered(&mut app);
    assert!(says(&mut app, "The licence server can't be reached"));
    computer.server.set(Mode::Normal);
    press(&mut app, "Try again");
    answered(&mut app);
    assert_eq!((locked(&app), page(&app)), (false, Page::Table));
    assert!(says(&mut app, "Trial: 1 h left") && says(&mut app, "New game"));
    drop(app);

    // With internet nothing has to be done.
    let (_folder, storage) = folder();
    let mut app = open(&Computer::that_tries(Some(HOUR)).client(), &storage);
    wait_for(&mut app, |app| !locked(app));
    assert!(says(&mut app, "New game"));
}

#[test]
fn a_product_without_one_asks_for_a_key() {
    let (_folder, storage) = folder();
    let mut app = open(&Computer::that_tries(None).client(), &storage);
    wait_for(&mut app, |app| !told(app, TrialNews::Starting));
    assert!(locked(&app) && says(&mut app, "Bromar needs a licence key"));
    assert!(!says(&mut app, "Try again"));
}

#[test]
fn it_warns_once_then_locks_with_the_game_saved_and_a_key_goes_on() {
    let computer = Computer::that_tries(Some(HOUR));
    let client = computer.client();
    client.check().expect("an answer");
    let (_folder, storage) = folder();
    let mut app = open(&client, &storage);
    begin(&mut app);
    assert!(!says(&mut app, "of trial left"));
    play(&client, 56);
    wait_for(&mut app, |app| told(app, TrialNews::Ending));
    assert!(says(&mut app, "of trial left. Your game will be saved"));
    press(&mut app, "All right");
    assert!(!says(&mut app, "of trial left"));

    app.world_mut().resource_mut::<Desk>().recruit((place("iberia"), bromar_rules::Kind::Foot), 2);
    let draft = app.world().resource::<Desk>().draft.clone();
    play(&client, 4);
    wait_for(&mut app, locked);
    assert!(says(&mut app, "The trial is over"));
    wait_for(&mut app, |_| storage.games().len() == 1);

    write(&mut app, KEY);
    press(&mut app, "Activate");
    answered(&mut app);
    assert_eq!((locked(&app), page(&app)), (false, Page::Table));
    assert_eq!(app.world().resource::<Desk>().draft, draft, "the orders are still there");
    assert!(!told(&app, TrialNews::Ending));
}

#[test]
fn a_key_can_be_entered_before_it_is_over() {
    let computer = Computer::that_tries(Some(HOUR));
    let client = computer.client();
    client.check().expect("an answer");
    let (_folder, storage) = folder();
    let mut app = open(&client, &storage);
    press(&mut app, "Enter a key");
    assert_eq!(page(&app), Page::Licence);
    assert!(says(&mut app, "Trial: 1 h left") && says(&mut app, "Back"));
    write(&mut app, KEY);
    press(&mut app, "Activate");
    answered(&mut app);
    assert_eq!(page(&app), Page::Table);
    assert!(client.status().is_licensed() && !says(&mut app, "Trial:"));
}

#[test]
fn the_time_left_is_told_without_laying_anything_out_anew() {
    let trial = |remaining| Outcome::Trial { remaining, limit: 2 * HOUR };
    let mut app = quiet(trial(HOUR), None);
    app.insert_resource(Page::Settings);
    (0..2).for_each(|_| app.update());
    assert!(says(&mut app, "Trial: 1 h left"));
    let lines = |app: &mut App| -> Vec<Entity> {
        app.world_mut().query_filtered::<Entity, With<Text>>().iter(app.world()).collect()
    };
    let before = lines(&mut app);
    let mut permit = app.world_mut().resource_mut::<Permit>();
    permit.bypass_change_detection().status = trial(HOUR / 2);
    app.update();
    assert!(says(&mut app, "Trial: 30 min left"));
    assert_eq!(lines(&mut app), before);
}

#[test]
fn a_virtual_machine_is_told_why_it_gets_none() {
    let mut app = quiet(Outcome::NeedsActivation, None);
    app.world_mut().resource_mut::<Permit>().virtual_machine = true;
    (0..2).for_each(|_| app.update());
    assert!(says(&mut app, "doesn't work in a virtual machine"));
    assert!(app.world().get_resource::<Licensing>().is_none());
    assert!(!texts(&mut app).iter().any(|text| text == "Try again"));
}
