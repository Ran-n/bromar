/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:39.275858
+ Revised: 	2026/12/28 00:50:06.797105
*/

//! The handle as the game uses it, against a local server: real threads and downloads, a scratch
//! program, and never the registry, the real folders or a forge.

mod checks;
mod closing;
mod updates;
mod world;

use world::{NEW, World, version};

use super::*;

#[test]
fn a_copy_built_from_source_does_nothing() {
    let mut options = Options::new(Settings::default());
    options.timers = Timers::Never;
    let updater = Updater::start(options);
    updater.check_now();
    updater.install();
    assert_eq!(updater.state(), State::SourceBuild);
    assert_eq!(updater.changed_settings(), None);
    assert_eq!(updater.shut_down(), None);
    assert_eq!(updater.restart(&[]), Restart::NothingReady);
}

#[test]
fn an_earlier_setup_that_stopped_is_told_until_dismissed() {
    let world = World::new();
    let stopped = crate::install::PendingSetup {
        version: version(NEW),
        page: "https://example.invalid/new".to_owned(),
        log: PathBuf::from("setup.log"),
    };
    let updater = world.start_after(Settings::default(), Some(stopped));
    let state = world::until(&updater, |state| *state != State::NotCheckedYet);
    let State::StoppedPartWay { version: told, log, .. } = state else { panic!("{state:?}") };
    assert_eq!((told, log), (version(NEW), PathBuf::from("setup.log")));
    updater.dismiss();
    world::until(&updater, |state| *state == State::NotCheckedYet);
}
