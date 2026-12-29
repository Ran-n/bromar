/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:43.365121
+ Revised: 	2026/12/29 12:02:11.196130
*/

//! Keeps games and choices in a folder of its own.

use bromar_rivals::{Setup, Skill};
use bromar_rules::Victory;
use bromar_storage::{GameId, Keeper, Look, Settings, Storage};
use bromar_world::World;
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn choices_are_remembered() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(&folder.path().join("deep/down"));
    assert_eq!(storage.settings(), Settings::default());
    let home = World::More.region(3);
    let setup = Setup {
        home,
        rivals: 2,
        skill: Skill::Fierce,
        clock: Some(60),
        seed: 1,
        victory: Victory::Dominion,
    };
    let chosen = Settings { look: Look::WarRoom, setup: Some(setup), ..Settings::default() };
    storage.remember(&chosen).expect("room on the disk");
    assert_eq!(storage.settings(), chosen);
}

#[test]
fn damaged_or_older_choices_still_open() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let settings = |text: &str| {
        fs::write(folder.path().join("settings.json"), text).expect("room on the disk");
        storage.settings()
    };
    assert_eq!(settings("{ no"), Settings::default());
    assert!(folder.path().join("settings.bad.json").exists(), "a damaged file is put aside");
    assert_eq!(settings("{\"music\": 2}"), Settings { music: 2, ..Settings::default() });
    let one_unknown = "{\"look\": \"from-the-future\", \"music\": 3, \"other\": [1]}";
    assert_eq!(settings(one_unknown), Settings { music: 3, ..Settings::default() });
}

#[test]
fn the_language_of_the_installer_is_taken_once() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path()).installed_in(folder.path());
    let mut settings = Settings { language: Some("gl".to_owned()), ..Settings::default() };
    let start = |settings: &mut Settings, note: Option<&str>| {
        if let Some(note) = note {
            fs::write(folder.path().join("language.txt"), note).expect("room on the disk");
        }
        storage.follow_installer(settings);
        settings.language.clone().expect("a language")
    };
    assert_eq!(start(&mut settings, None), "gl", "a portable copy has no note");
    assert_eq!(start(&mut settings, Some("")), "gl", "an empty note says nothing");
    assert_eq!(start(&mut settings, Some("en 2026-12-28 17:00:00\r\n")), "en");
    settings.language = Some("gl".to_owned());
    assert_eq!(start(&mut settings, None), "gl", "chosen in the game afterwards");
    assert_eq!(start(&mut settings, Some("en 2026-12-29 09:00:00")), "en", "installed again");
}

#[test]
fn only_one_copy_holds_the_games() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let patience = Duration::from_secs(20);
    let first = storage.claim(patience).expect("nobody else is there");
    let second = std::thread::spawn({
        let storage = storage.clone();
        move || storage.claim(patience).is_some()
    });
    let since = Instant::now();
    while !first.called() {
        assert!(since.elapsed() < patience, "the second copy never calls");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!second.join().expect("no panic"), "it goes away once it is answered");
    drop(first);
    let third = storage.claim(patience).expect("the first one is gone");
    assert!(!third.called());
}

#[test]
fn games_are_listed_the_last_one_first() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    assert_eq!((storage.games().len(), storage.fresh()), (0, GameId(1)));
    for id in [2, 7, 3] {
        storage.keep(GameId(id), &format!("game {id}")).expect("room on the disk");
        std::thread::sleep(Duration::from_millis(20));
    }
    fs::write(folder.path().join("games/notes.txt"), "mine").expect("room on the disk");
    fs::write(folder.path().join("games/game-x.json"), "").expect("room on the disk");
    let ids: Vec<_> = storage.games().into_iter().map(|(id, _)| id.0).collect();
    assert_eq!((ids, storage.fresh()), (vec![3, 7, 2], GameId(8)));
    assert_eq!(storage.game(GameId(7)).expect("the game"), "game 7");
    storage.forget(GameId(7)).expect("it goes");
    storage.forget(GameId(7)).expect("gone is gone");
    assert!(storage.game(GameId(7)).is_err());
}

#[test]
fn closing_waits_for_the_last_file() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let keeper = Keeper::new(storage.clone()).expect("a thread");
    (0..50).for_each(|turn| keeper.keep(GameId(1), format!("turn {turn}")));
    keeper.keep(GameId(2), "other".to_owned());
    keeper.forget(GameId(2));
    drop(keeper);
    assert_eq!(storage.game(GameId(1)).expect("the game"), "turn 49");
    assert_eq!(storage.games().len(), 1);
}

#[test]
fn a_disk_that_refuses_is_told() {
    let folder = tempfile::tempdir().expect("a folder");
    let blocked = folder.path().join("file");
    fs::write(&blocked, "in the way").expect("room on the disk");
    let keeper = Keeper::new(Storage::at(&blocked)).expect("a thread");
    keeper.keep(GameId(1), "game".to_owned());
    let since = Instant::now();
    while keeper.failure().is_none() {
        assert!(since.elapsed() < Duration::from_secs(20), "nobody complains");
        std::thread::yield_now();
    }
}

#[test]
fn what_the_disk_refused_is_done_again_but_never_over_something_newer() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let in_the_way = folder.path().join("games");
    std::fs::write(&in_the_way, "").expect("room on the disk");
    let keeper = Keeper::new(storage.clone()).expect("a thread");
    keeper.keep(GameId(1), "old".to_owned());
    keeper.keep(GameId(2), "two".to_owned());
    let mut failed = 0;
    while failed < 2 {
        failed += usize::from(keeper.failure().is_some());
        std::thread::yield_now();
    }
    assert_eq!(keeper.refused(GameId(1)).as_deref(), Some("old"));
    std::fs::remove_file(&in_the_way).expect("it was there");
    keeper.keep(GameId(1), "new".to_owned());
    keeper.try_again();
    assert!(keeper.finish().is_empty());
    assert_eq!(storage.game(GameId(1)).expect("saved"), "new");
    assert_eq!(storage.game(GameId(2)).expect("saved"), "two");
}
