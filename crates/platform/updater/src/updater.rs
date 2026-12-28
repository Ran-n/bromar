/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:40.295728
+ Revised: 	2026/12/28 00:50:07.125287
*/

//! The handle that the game holds. Everything slow happens on the updater's own threads: one keeps
//! the state (`control`), one lives as long as each check, one as long as each download.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use semver::Version;

use crate::state::{AutomaticChecks, Settings, SourceFailure, State};
use crate::system;
use crate::target::{Build, build};

mod checking;
mod control;
mod downloading;
mod parts;
mod shared;

use control::{Control, Message};
use parts::Parts;
use shared::Shared;

const LOG: &str = "bromar::update";
/// How long closing waits for a download to stop.
const CLOSING_WAIT: Duration = Duration::from_secs(5);

/// Raised when data written by a newer version of the game is met.
static NEWER_DATA: AtomicBool = AtomicBool::new(false);

/// Says that a save or the settings were written by a newer version than this one. The updater then
/// checks at once, whatever the automatic setting, and offers a skipped version too; it goes on
/// trying until a source answers. Also for settings that can't be opened at all. It may be called
/// from anywhere, before [`Updater::start`] too.
pub fn report_newer_data() {
    NEWER_DATA.store(true, Ordering::SeqCst);
}

/// Whether the updater may check on its own at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timers {
    Run,
    /// For a game driven by a test.
    Never,
}

/// How to start.
#[derive(Debug, Clone)]
pub struct Options {
    /// As they were kept.
    pub settings: Settings,
    pub timers: Timers,
    /// Downloads go into `updates` in here.
    pub cache: PathBuf,
}

impl Options {
    /// The usual ones, with this person's own cache folder.
    #[must_use]
    pub fn new(settings: Settings) -> Self {
        let folders = directories::ProjectDirs::from("", "", "Bromar");
        let cache = folders.map_or_else(
            || std::env::temp_dir().join("Bromar"),
            |folders| folders.cache_dir().to_owned(),
        );
        Self { settings, timers: Timers::Run, cache }
    }
}

/// What [`Updater::restart`] came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restart {
    /// The new version opens, or its setup runs and then opens it.
    Started,
    /// The setup couldn't run, so nothing was updated: this version was opened again.
    Reopened,
    /// Nothing opens: the player has to start the game.
    Failed,
    /// No update was ready.
    NothingReady,
}

/// The running updater. Commands return at once and show in [`Updater::state`] a moment later.
/// Dropping it stops its threads without waiting for them.
pub struct Updater {
    shared: Arc<Shared>,
    /// `None` for a copy built from source, which has nothing to do.
    control: Option<Sender<Message>>,
}

impl Updater {
    /// Starts it, when the window has opened: the first check comes 2 seconds later. Also marks the
    /// game as running for the installer, until the process ends.
    #[must_use]
    pub fn start(options: Options) -> Self {
        system::hold_running_mark();
        match build() {
            Build::Source => Self {
                shared: Arc::new(Shared::new(State::SourceBuild, options.settings)),
                control: None,
            },
            release @ Build::Release(_) => {
                let settings = options.settings.clone();
                Self::with(settings, move || Parts::real(release, &options))
            }
        }
    }

    /// `parts` is called on the updater's thread, since finding out about this copy reads the
    /// registry.
    fn with(settings: Settings, parts: impl FnOnce() -> Parts + Send + 'static) -> Self {
        let shared = Arc::new(Shared::new(State::NotCheckedYet, settings.clone()));
        let (sender, receiver) = mpsc::channel();
        let (theirs, back) = (shared.clone(), sender.clone());
        let spawned = std::thread::Builder::new()
            .name("bromar-update-control".to_owned())
            .spawn(move || Control::new(parts(), theirs, back, settings).run(&receiver));
        if let Err(error) = spawned {
            tracing::error!(target: LOG, %error, "the updater couldn't start");
            shared.view().state = State::CheckFailed { reasons: checking::crashed() };
            return Self { shared, control: None };
        }
        Self { shared, control: Some(sender) }
    }

    /// Where things stand. Cheap enough for every frame.
    #[must_use]
    pub fn state(&self) -> State {
        self.shared.view().state.clone()
    }

    /// The choices as they are now.
    #[must_use]
    pub fn settings(&self) -> Settings {
        self.shared.view().settings.clone()
    }

    /// The choices to save, once after each change.
    #[must_use]
    pub fn changed_settings(&self) -> Option<Settings> {
        let mut view = self.shared.view();
        std::mem::take(&mut view.unsaved).then(|| view.settings.clone())
    }

    /// Why the check that the player asked for failed, also while an offer known from before is the
    /// state. Gone with [`Updater::dismiss`] or the next answer. Checks made by themselves never
    /// set it.
    #[must_use]
    pub fn failed_check(&self) -> Option<Vec<SourceFailure>> {
        self.shared.view().failed_check.clone()
    }

    /// Asks the sources now, unless a check or a download is under way.
    pub fn check_now(&self) {
        self.tell(Message::Check);
    }

    /// Downloads the offered version and puts it in place. Does nothing without an offer. When
    /// everyone's installed copy is updated, Windows asks for permission before
    /// [`State::ReadyToRestart`].
    pub fn install(&self) {
        self.tell(Message::Install);
    }

    /// Stops the download and deletes it. Does nothing once the new version is being put in place.
    pub fn cancel(&self) {
        self.shared.cancel_download();
    }

    /// Doesn't offer `version` or older ones again.
    pub fn skip(&self, version: Version) {
        self.tell(Message::Skip(version));
    }

    /// Offers the skipped version again and checks at once.
    pub fn stop_skipping(&self) {
        self.tell(Message::StopSkipping);
    }

    /// Hides what the notice shows: an offer until the next start or another version, a failure for
    /// good.
    pub fn dismiss(&self) {
        self.tell(Message::Dismiss);
    }

    pub fn set_automatic(&self, choice: AutomaticChecks) {
        self.tell(Message::Automatic(choice));
    }

    /// Stops a download and waits for that, at most 5 seconds. Call it on every way out. The answer
    /// is a version that is ready to start, also one that got ready just now: call
    /// [`Updater::restart`] then, or an installed copy's update is lost.
    #[must_use]
    pub fn shut_down(&self) -> Option<Version> {
        let thread = self.shared.close();
        self.tell(Message::Stop);
        if let Some(thread) = thread {
            let deadline = Instant::now() + CLOSING_WAIT;
            while !thread.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            if !thread.is_finished() {
                tracing::warn!(target: LOG, "the download didn't stop in time");
            }
        }
        self.shared.ready_version()
    }

    /// Starts the version that is ready, as the last thing before the process ends. `arguments`
    /// reopen what the player had open; only a portable copy gets them, since a setup opens the
    /// game without any.
    #[must_use]
    pub fn restart(&self, arguments: &[String]) -> Restart {
        let Some(ready) = self.shared.take_ready() else { return Restart::NothingReady };
        let Err(error) = ready.replacer.restart(&ready.program, arguments) else {
            tracing::info!(target: LOG, version = %ready.version, "started the update");
            return Restart::Started;
        };
        tracing::error!(target: LOG, %error, "the update couldn't be started");
        if !ready.replacer.installs_on_restart() {
            return Restart::Failed;
        }
        match ready.replacer.reopen(&ready.program, arguments) {
            Ok(()) => Restart::Reopened,
            Err(error) => {
                tracing::error!(target: LOG, %error, "this version couldn't be opened again");
                Restart::Failed
            }
        }
    }

    fn tell(&self, message: Message) {
        let Some(control) = &self.control else { return };
        if control.send(message).is_err() {
            tracing::debug!(target: LOG, "the updater has already stopped");
        }
    }
}

impl Drop for Updater {
    fn drop(&mut self) {
        drop(self.shared.close());
        self.tell(Message::Stop);
    }
}

#[cfg(test)]
mod tests;
