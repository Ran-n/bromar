/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:01.858384
+ Revised: 	2026/12/28 00:59:01.858384
*/

//! Closes the program in the middle of a game and goes on with it.

use crate::{begin, place, press, start, texts, until};
use bevy::app::AppExit;
use bevy::prelude::*;
use bromar_storage::{GameId, Storage};
use bromar_ui_shared::shelf::{Ask, Shelf, Trouble};
use bromar_ui_shared::{Desk, Prefs, Stage};
use std::time::{Duration, Instant};

fn ask(app: &mut App, wish: Ask) {
    app.world_mut().write_message(wish);
    app.update();
    app.update();
}

/// Closes the program the way a window does.
fn close(mut app: App) {
    app.world_mut().write_message(AppExit::Success);
    app.update();
}

fn turn(app: &mut App) {
    press(app, KeyCode::Enter);
    until(app, Stage::March);
    until(app, Stage::Orders);
}

#[test]
fn a_game_goes_on_after_the_program_was_closed() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let mut app = start(storage.clone());
    app.world_mut().resource_mut::<Prefs>().0.hurry = true;
    begin(&mut app);
    app.world_mut().resource_mut::<Desk>().click(place("gaul"));
    turn(&mut app);
    // Orders that were not carried out yet are kept too.
    app.world_mut().resource_mut::<Desk>().recruit(place("iberia"), 2);
    let before = app.world().resource::<Desk>().clone();
    close(app);
    assert_eq!(storage.games().len(), 1);

    let mut app = start(storage);
    assert!(texts(&mut app).iter().any(|text| text == "Continue" || text == "Continuar"));
    let id = app.world().resource::<Shelf>().unfinished().expect("a game to go on with").id;
    ask(&mut app, Ask::Open(id));
    until(&mut app, Stage::Orders);
    let after = app.world().resource::<Desk>();
    assert_eq!(after.table.game, before.table.game);
    assert_eq!((&after.draft, &after.news), (&before.draft, &before.news));
    assert!(app.world().resource::<Prefs>().0.hurry);
}

#[test]
fn games_do_not_write_over_each_other_and_can_be_deleted() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let mut app = start(storage.clone());
    for _ in 0..2 {
        begin(&mut app);
        ask(&mut app, Ask::Leave);
        until(&mut app, Stage::Start);
    }
    let ids: Vec<_> = app.world().resource::<Shelf>().0.iter().map(|kept| kept.id).collect();
    assert_eq!(ids, [GameId(2), GameId(1)]);
    ask(&mut app, Ask::Forget(GameId(1)));
    close(app);
    assert_eq!(storage.games().iter().map(|(id, _)| *id).collect::<Vec<_>>(), [GameId(2)]);
}

#[test]
fn a_damaged_game_is_told_and_stays_out_of_the_way() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    storage.keep(GameId(1), "{ broken").expect("room on the disk");
    storage.keep(GameId(2), "{\"format\": 99}").expect("room on the disk");
    let mut app = start(storage.clone());
    assert!(app.world().resource::<Shelf>().unfinished().is_none());
    for (id, told) in [(1, Trouble::NotRead), (2, Trouble::TooNew), (3, Trouble::NotRead)] {
        ask(&mut app, Ask::Open(GameId(id)));
        assert_eq!(*app.world().resource::<Trouble>(), told);
        assert_eq!(*app.world().resource::<State<Stage>>().get(), Stage::Start);
    }
    begin(&mut app);
    close(app);
    assert_eq!(storage.game(GameId(1)).expect("still there"), "{ broken");
    assert_eq!(storage.games().len(), 3);
}

#[test]
fn what_the_disk_refused_is_saved_in_the_end() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let in_the_way = folder.path().join("games");
    std::fs::write(&in_the_way, "").expect("room on the disk");
    let mut app = start(storage.clone());
    begin(&mut app);
    let since = Instant::now();
    while *app.world().resource::<Trouble>() != Trouble::NotSaved {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(30), "nobody is told");
    }
    std::fs::remove_file(&in_the_way).expect("it was there");
    close(app);
    assert_eq!(storage.games().len(), 1);
}

#[test]
fn a_new_game_leaves_alone_what_another_program_saved_meanwhile() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let mut app = start(storage.clone());
    storage.keep(GameId(1), "from elsewhere").expect("room on the disk");
    begin(&mut app);
    close(app);
    assert_eq!(storage.game(GameId(1)).expect("still there"), "from elsewhere");
    assert_eq!(storage.games().len(), 2);
}
