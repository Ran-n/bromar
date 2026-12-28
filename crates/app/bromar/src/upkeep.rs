/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:00.627009
+ Revised: 	2026/12/28 00:59:00.627009
*/

//! Joins the updater to the game: shows where it stands, does what the screen asks for, remembers
//! its choices and starts a new version when the program closes.

use bevy::app::AppExit;
use bevy::prelude::*;
use bromar_storage::{Storage, Updates};
use bromar_ui_shared::Prefs;
use bromar_ui_shared::upkeep::{Fetched, Renew, Upkeep};
use bromar_updater::{
    AutomaticChecks, Options, Restart, Settings, State, Updater, Version, current_version,
};

/// The updater, from when the window is there until the program closes.
#[derive(Resource)]
pub struct Renewer {
    updater: Updater,
    storage: Option<Storage>,
}

pub fn open(app: &mut App, storage: Option<Storage>) {
    let start = move |prefs: ResMut<Prefs>, upkeep: ResMut<Upkeep>, mut commands: Commands| {
        let updater = start(prefs, upkeep);
        commands.insert_resource(Renewer { updater, storage: storage.clone() });
    };
    app.add_systems(Startup, start);
    let relay = (answer, relay).chain().run_if(resource_exists::<Renewer>);
    app.add_systems(Update, relay);
}

fn start(mut prefs: ResMut<Prefs>, mut upkeep: ResMut<Upkeep>) -> Updater {
    let now = current_version();
    let updates = &mut prefs.0.updates;
    let updater = Updater::start(Options::new(to_updater(updates)));
    upkeep.arrived = arrived(updates.last_run.as_deref(), &now);
    upkeep.missed = updates.missed.take().filter(|_| upkeep.arrived.is_none());
    updates.last_run = Some(now.to_string());
    updater
}

/// The version now running, if an older one ran before it.
fn arrived(last_run: Option<&str>, now: &Version) -> Option<Version> {
    let before = Version::parse(last_run?).ok()?;
    (before < *now).then(|| now.clone())
}

fn answer(
    mut asked: MessageReader<Renew>,
    renewer: Res<Renewer>,
    mut upkeep: ResMut<Upkeep>,
    mut exit: MessageWriter<AppExit>,
) {
    let updater = &renewer.updater;
    for ask in asked.read() {
        match ask {
            Renew::Check => updater.check_now(),
            Renew::Install => updater.install(),
            Renew::Cancel => updater.cancel(),
            Renew::Skip(version) => updater.skip(version.clone()),
            Renew::StopSkipping => updater.stop_skipping(),
            Renew::Automatic(choice) => updater.set_automatic(*choice),
            Renew::Dismiss => {
                (upkeep.arrived, upkeep.missed) = (None, None);
                updater.dismiss();
            }
            Renew::Restart => {
                exit.write(AppExit::Success);
            }
        }
    }
}

/// Shows what changed in the updater. A version that got ready starts at once: the person asked
/// for that, and the game is saved on the way out.
fn relay(
    renewer: Res<Renewer>,
    (mut upkeep, mut fetched): (ResMut<Upkeep>, ResMut<Fetched>),
    mut prefs: ResMut<Prefs>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut state = renewer.updater.state();
    let far =
        if let State::Downloading { progress, .. } = &mut state { progress.take() } else { None };
    fetched.set_if_neq(Fetched(far));
    if upkeep.state != state {
        if matches!(state, State::ReadyToRestart { .. }) {
            exit.write(AppExit::Success);
        }
        upkeep.state = state;
    }
    let failed = renewer.updater.failed_check();
    if upkeep.failed != failed {
        upkeep.failed = failed;
    }
    if let Some(changed) = renewer.updater.changed_settings() {
        from_updater(&mut prefs.0.updates, &changed);
    }
}

/// Stops a download, and starts the version that is ready. The games are on the disk by now.
pub fn close(renewer: Option<Res<Renewer>>, mut prefs: ResMut<Prefs>) {
    let Some(renewer) = renewer else { return };
    let Some(version) = renewer.updater.shut_down() else { return };
    // Noted before the other program opens and reads it. A version that did start ignores it.
    prefs.0.updates.missed = Some(version.to_string());
    if let Some(Err(error)) = renewer.storage.as_ref().map(|storage| storage.remember(&prefs.0)) {
        error!("it could not be noted that an update is on its way: {error}");
    }
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let done = renewer.updater.restart(&arguments);
    if !matches!(done, Restart::Started) {
        error!("the update did not start: {done:?}");
    }
}

fn to_updater(updates: &Updates) -> Settings {
    let automatic = if updates.automatic { AutomaticChecks::On } else { AutomaticChecks::Off };
    Settings {
        automatic,
        last_check: updates.last_check.and_then(|at| i64::try_from(at).ok()),
        skipped: updates.skipped.as_deref().and_then(Settings::skipped_from),
    }
}

fn from_updater(updates: &mut Updates, changed: &Settings) {
    updates.automatic = changed.automatic == AutomaticChecks::On;
    updates.last_check = changed.last_check.and_then(|at| u64::try_from(at).ok());
    updates.skipped = changed.skipped.as_ref().map(Version::to_string);
}
