/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.700531
+ Revised: 	2026/12/28 12:11:18.135002
*/

//! What the answers of the licence server mean. The client crate tests how it gets them.

use bromar_licence::test_support::{Computer, KEY, Mode};
use bromar_licence::{Day, Notice, Outcome, Timestamp, can_check, failed, notice};

#[test]
fn the_built_in_keys_are_read() {
    assert_eq!(bromar_licence::config().trusted_keys.len(), 2);
}

#[test]
fn a_key_opens_the_game_also_after_a_restart() {
    let computer = Computer::new();
    let before = computer.client().status();
    assert_eq!(notice(&before), Some(Notice::AskForKey));
    let done = computer.client().activate(KEY).expect("room in memory");
    assert_eq!(notice(&done), None);
    assert!(computer.client().status().is_licensed());
}

#[test]
fn a_malformed_key_is_never_sent() {
    let computer = Computer::new();
    let done = computer.client().activate("BRN-1234").expect("an answer");
    assert_eq!((notice(&done), computer.server.calls()), (Some(Notice::InvalidKey), 0));
}

#[test]
fn every_refusal_has_its_words() {
    for (code, status, said) in [
        ("invalid_key", 404, Notice::InvalidKey),
        ("already_activated", 409, Notice::InUseElsewhere),
        ("licence_revoked", 403, Notice::Revoked),
        ("licence_expired", 403, Notice::Ended(None)),
        ("product_unavailable", 403, Notice::Withdrawn),
        ("rate_limited", 429, Notice::Wait { minutes: 2 }),
    ] {
        let computer = Computer::new();
        computer.server.set(Mode::Refuse(code, status));
        let done = computer.client().activate(KEY).expect("an answer");
        assert_eq!(notice(&done), Some(said), "{code}");
    }
    let computer = Computer::new();
    computer.server.set(Mode::Offline);
    let done = computer.client().activate(KEY).expect("an answer");
    assert_eq!(notice(&done), Some(Notice::Unreachable));
}

#[test]
fn a_month_without_internet_asks_for_a_check_that_can_fail_and_then_work() {
    let computer = Computer::activated();
    let client = computer.client();
    computer.server.set(Mode::Offline);
    computer.wait(29);
    assert!(client.status().is_licensed());
    computer.wait(2);
    let status = client.status();
    assert_eq!(notice(&status), Some(Notice::NeedsInternet));
    assert!(can_check(&status));
    let why = client.check().expect_err("nobody answers");
    assert_eq!(failed(&why), Notice::NotConfirmed);
    computer.server.set(Mode::Normal);
    assert!(client.check().expect("an answer").is_licensed());
}

#[test]
fn a_licence_that_ends_says_when_and_a_cancelled_one_needs_a_new_key() {
    let computer = Computer::activated();
    let client = computer.client();
    let ends = Timestamp::now() + jiff::SignedDuration::from_hours(48);
    computer.server.end_at(ends);
    client.check().expect("an answer");
    computer.server.set(Mode::Refuse("licence_expired", 403));
    let status = client.check().expect("an answer");
    assert_eq!(notice(&status), Some(Notice::Ended(Some(Day::from(ends)))));
    assert!(can_check(&status));

    computer.server.set(Mode::Refuse("licence_revoked", 403));
    let status = client.check().expect("an answer");
    assert_eq!(notice(&status), Some(Notice::Revoked));
    assert!(!can_check(&status));
}

#[test]
fn a_licence_that_cannot_be_saved_is_no_licence() {
    let client = Computer::new().client_on_a_full_disk();
    client.activate(KEY).expect_err("there is no room");
    assert!(!client.status().is_licensed());
}

#[test]
fn days_are_those_of_this_computer() {
    jiff::tz::TimeZone::try_system().expect("the time zone of this computer");
    let at = Timestamp::from_second(1_800_000_000).expect("a moment");
    let day = Day::from(at);
    assert_eq!((day.year, day.month), (2027, 1));
    assert!([14, 15, 16].contains(&day.day), "{day:?}");
    assert_eq!(notice(&Outcome::Expired { at: Some(at) }), Some(Notice::Ended(Some(day))));
}

/// Windows keeps the file readable only for this account; the state never lies there in the open.
#[cfg(windows)]
#[test]
fn a_folder_of_ones_own_keeps_a_licence_apart() {
    let folder = tempfile::tempdir().expect("a folder");
    let client = bromar_licence::client(Some(folder.path()));
    assert_eq!(client.status(), Outcome::NeedsActivation);
    assert_eq!(client.get_key_url(), "https://clavren.breren.com/apply?product=bromar");
}

#[test]
#[ignore = "goes online to clavren.breren.com, with the test licence in BROMAR_LICENCE_TEST_KEY"]
fn the_test_licence_is_accepted_by_the_real_server() {
    use clavren_client::clock::SystemClock;
    use clavren_client::store::MemoryStore;
    use clavren_client::transport::HttpTransport;
    let key = std::env::var("BROMAR_LICENCE_TEST_KEY").expect("BROMAR_LICENCE_TEST_KEY has it");
    let mut config = bromar_licence::config();
    config.device_name = format!("{} (live test)", config.device_name);
    let transport = Box::new(HttpTransport::new(bromar_licence::SERVER));
    let store = Box::new(MemoryStore::default());
    let client = clavren_client::Client::new(config, store, transport, Box::new(SystemClock));
    let done = client.activate(&key).expect("room in memory");
    assert!(matches!(done, Outcome::Licensed { test: true, .. }), "{done:?}");
    assert!(client.check().expect("an answer").is_licensed());
}
