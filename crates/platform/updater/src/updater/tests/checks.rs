/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:34.905609
+ Revised: 	2026/12/28 12:11:18.165113
*/

use crate::release::ReleaseError;
use crate::test_forge::Reply;

use super::super::*;
use super::world::{CURRENT, NEW, World, is_offer, until, version};

fn settings(automatic: AutomaticChecks, skipped: Option<&str>) -> Settings {
    Settings { automatic, last_check: Some(control::now()), skipped: skipped.map(version) }
}

#[test]
fn every_start_checks_by_itself_however_recent_the_last_check() {
    let world = World::new();
    let updater = world.start_after(settings(AutomaticChecks::On, None), None);
    let State::Available { version: offered, page, hidden } = until(&updater, is_offer) else {
        unreachable!()
    };
    assert_eq!((offered, page.as_str(), hidden), (version(NEW), "https://hub/1.1.0", false));
    assert_eq!(world.checks(), 1);
}

#[test]
fn nothing_is_asked_with_automatic_checks_off() {
    let world = World::new();
    let updater = world.start();
    std::thread::sleep(Duration::from_secs(4));
    assert_eq!((updater.state(), world.checks()), (State::NotCheckedYet, 0));
    updater.set_automatic(AutomaticChecks::On);
    until(&updater, is_offer);
    assert_eq!(updater.settings().automatic, AutomaticChecks::On);
}

#[test]
fn data_from_a_newer_version_checks_whatever_was_chosen() {
    let world = World::new();
    world.newer_data.store(true, Ordering::SeqCst);
    let updater = world.start_after(settings(AutomaticChecks::Off, Some(NEW)), None);
    until(&updater, is_offer);
    assert!(!world.newer_data.load(Ordering::SeqCst), "asked for once");
}

#[test]
fn a_check_says_when_it_was_and_hands_the_time_back_once() {
    let world = World::new();
    world.publish(CURRENT);
    let updater = world.start();
    updater.check_now();
    let State::UpToDate { at } = until(&updater, |state| matches!(state, State::UpToDate { .. }))
    else {
        unreachable!()
    };
    assert!((control::now() - at).abs() < 60, "{at}");
    assert_eq!(updater.changed_settings().and_then(|settings| settings.last_check), Some(at));
    assert_eq!(updater.changed_settings(), None);
}

#[test]
fn a_failed_check_names_each_source_and_keeps_a_known_offer() {
    let world = World::new();
    world.answer(&Reply::status(429));
    let updater = world.start();
    updater.check_now();
    let failed = until(&updater, |state| matches!(state, State::CheckFailed { .. }));
    let reason = ReleaseError::Http(crate::HttpError::Status(429));
    let reasons = ["GitHub", "GitLab"]
        .map(|source| SourceFailure { source: source.to_owned(), reason: reason.clone() });
    assert_eq!(failed, State::CheckFailed { reasons: reasons.to_vec() });
    assert_eq!(updater.settings().last_check, None, "only an answer counts");

    world.publish(NEW);
    updater.check_now();
    until(&updater, is_offer);
    assert_eq!(updater.failed_check(), None);
    world.answer(&Reply::status(429));
    updater.check_now();
    let deadline = Instant::now() + Duration::from_secs(20);
    while updater.failed_check().is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(updater.failed_check(), Some(reasons.to_vec()));
    assert!(is_offer(&updater.state()));
    updater.dismiss();
    until(&updater, |_| updater.failed_check().is_none());
    assert!(matches!(updater.state(), State::Available { hidden: false, .. }));
}

#[test]
fn a_skipped_version_is_quiet_until_a_newer_one_or_a_change_of_mind() {
    let world = World::new();
    let updater = world.offering();
    updater.skip(version(NEW));
    until(&updater, |state| *state == State::Skipped { version: version(NEW) });
    assert_eq!(updater.changed_settings().unwrap().skipped, Some(version(NEW)));
    updater.stop_skipping();
    until(&updater, is_offer);
    assert_eq!(updater.settings().skipped, None);

    updater.skip(version(NEW));
    world.publish("1.2.0");
    updater.check_now();
    // The skip shows a moment later, so the old offer can still be there.
    until(
        &updater,
        |state| matches!(state, State::Available { version: newer, .. } if *newer == version("1.2.0")),
    );
}

/// The answer was made without knowing of the choice, so it is asked again.
#[test]
fn skipping_during_a_check_is_not_undone_by_its_answer() {
    let world = World::new();
    let updater = world.offering();
    world.answer(&Reply::ok(b"{}".as_slice()).paced(1, Duration::from_millis(400)));
    updater.check_now();
    std::thread::sleep(Duration::from_millis(100));
    updater.skip(version(NEW));
    world.publish(NEW);
    until(&updater, |_| world.checks() == 3);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(updater.state(), State::Skipped { version: version(NEW) });
}

#[test]
fn a_hidden_offer_is_still_an_offer_and_another_version_shows_again() {
    let world = World::new();
    let updater = world.offering();
    updater.dismiss();
    until(&updater, |state| matches!(state, State::Available { hidden: true, .. }));
    world.publish("1.2.0");
    updater.check_now();
    until(&updater, |state| matches!(state, State::Available { hidden: false, .. }));
}

/// Nothing goes out but what any program must say.
#[test]
fn requests_say_nothing_of_the_player() {
    let world = World::new();
    drop(world.offering());
    let heads = world.forge.requests();
    assert_eq!(heads.len(), 2);
    for head in heads {
        for line in head.lines().skip(1) {
            let name = line.split(':').next().unwrap().to_ascii_lowercase();
            assert!(
                ["host", "accept", "user-agent", "accept-encoding"].contains(&name.as_str()),
                "{line}"
            );
        }
        assert!(head.to_ascii_lowercase().contains("user-agent: bromar/1.0.0"), "{head}");
    }
}
