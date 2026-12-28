/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:36.761087
+ Revised: 	2026/12/28 00:50:06.108068
*/

use crate::state::Stage;
use crate::test_forge::Reply;

use super::super::*;
use super::world::{NEW, PROGRAM, World, new_program, until, version};

#[test]
fn closing_never_waits_for_a_check() {
    let world = World::new();
    world.answer(&Reply::silent());
    let updater = world.start();
    updater.check_now();
    until(&updater, |state| *state == State::Checking);
    let started = Instant::now();
    assert_eq!(updater.shut_down(), None);
    assert!(started.elapsed() < Duration::from_secs(2), "{:?}", started.elapsed());
}

#[test]
fn closing_stops_a_download_and_leaves_nothing_behind() {
    let world = World::new();
    world.forge.route(PROGRAM, Reply::ok(new_program()).paced(10_000, Duration::from_millis(300)));
    let updater = world.offering();
    updater.install();
    until(&updater, |state| matches!(state, State::Downloading { progress: Some(_), .. }));
    let started = Instant::now();
    assert_eq!(updater.shut_down(), None);
    assert!(started.elapsed() < Duration::from_secs(6), "{:?}", started.elapsed());
    assert_eq!((world.program(), world.downloads_left()), (b"old".to_vec(), 0));
    assert_eq!(updater.restart(&[]), Restart::NothingReady);
}

#[test]
fn an_install_that_ends_while_closing_still_starts() {
    let world = World::new();
    *world.replacer.slowness.lock().unwrap() = Duration::from_millis(700);
    let updater = world.offering();
    updater.install();
    until(&updater, |state| matches!(state, State::Downloading { stage: Stage::Installing, .. }));
    updater.cancel();
    assert_eq!(updater.shut_down(), Some(version(NEW)));
    assert_eq!(updater.restart(&[]), Restart::Started);
}

#[test]
fn nothing_downloads_once_the_game_is_closing() {
    let world = World::new();
    let updater = world.offering();
    assert_eq!(updater.shut_down(), None);
    updater.install();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(world.forge.hits(PROGRAM), 0);
}
