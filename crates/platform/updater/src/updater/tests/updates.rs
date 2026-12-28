/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:37.544175
+ Revised: 	2026/12/28 00:50:06.315514
*/

use crate::signature::SecretKey;
use crate::state::{Stage, UpdateFailure};
use crate::test_forge::Reply;

use super::super::*;
use super::world::{NEW, PROGRAM, World, is_offer, new_program, until, version};

fn is_failure(state: &State) -> bool {
    matches!(state, State::InstallFailed { .. })
}

fn reason(state: State) -> UpdateFailure {
    let State::InstallFailed { reason, .. } = state else { panic!("{state:?}") };
    reason
}

#[test]
fn an_update_is_put_in_place_and_started_with_what_was_open() {
    let world = World::new();
    let updater = world.offering();
    updater.install();
    let ready = until(&updater, |state| matches!(state, State::ReadyToRestart { .. }));
    assert_eq!(ready, State::ReadyToRestart { version: version(NEW), close_within: None });
    assert_eq!((world.program(), world.downloads_left()), (new_program(), 0));

    updater.check_now();
    assert_eq!(updater.shut_down(), Some(version(NEW)));
    let open = ["autumn.bromar".to_owned()];
    assert_eq!(updater.restart(&open), Restart::Started);
    assert_eq!(*world.replacer.started.lock().unwrap(), [open.to_vec()]);
    assert_eq!(updater.restart(&open), Restart::NothingReady, "only once");
    assert_eq!(world.checks(), 1, "none while an update waits");
}

#[test]
fn a_setup_that_cannot_start_opens_this_version_again() {
    let world = World::new();
    world.replacer.is_refused.store(true, Ordering::SeqCst);
    let updater = world.offering();
    updater.install();
    until(&updater, |state| matches!(state, State::ReadyToRestart { .. }));
    assert!(updater.shut_down().is_some());
    assert_eq!(updater.restart(&[]), Restart::Reopened);
    assert_eq!(world.replacer.reopened.lock().unwrap().len(), 1);
}

#[test]
fn a_strangers_signature_is_refused_before_the_program_is_asked_for() {
    let world = World::new();
    world.sign_with(&SecretKey::generate().unwrap());
    let updater = world.offering();
    updater.install();
    assert_eq!(reason(until(&updater, is_failure)), UpdateFailure::NotSigned);
    assert_eq!((world.forge.hits(PROGRAM), world.program()), (0, b"old".to_vec()));
    updater.dismiss();
    until(&updater, is_offer);
}

#[test]
fn other_bytes_than_the_checksums_are_thrown_away_and_can_be_tried_again() {
    let world = World::new();
    world.forge.route(PROGRAM, Reply::ok(b"something else".as_slice()));
    let updater = world.offering();
    updater.install();
    assert_eq!(reason(until(&updater, is_failure)), UpdateFailure::Checksum);
    assert_eq!((world.program(), world.downloads_left()), (b"old".to_vec(), 0));
    world.forge.route(PROGRAM, Reply::ok(new_program()));
    updater.install();
    until(&updater, |state| matches!(state, State::ReadyToRestart { .. }));
}

#[test]
fn cancelling_leaves_everything_as_it_was() {
    let world = World::new();
    world.forge.route(PROGRAM, Reply::ok(new_program()).paced(10_000, Duration::from_millis(300)));
    let updater = world.offering();
    updater.install();
    let is_moving = |state: &State| {
        matches!(state, State::Downloading { progress: Some(_), stage: Stage::Fetching, .. })
    };
    until(&updater, is_moving);
    updater.cancel();
    until(&updater, is_offer);
    assert_eq!((world.program(), world.downloads_left()), (b"old".to_vec(), 0));
    world.forge.route(PROGRAM, Reply::ok(new_program()));
    updater.install();
    until(&updater, |state| matches!(state, State::ReadyToRestart { .. }));
}
