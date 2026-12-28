/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:30.385943
+ Revised: 	2026/12/28 00:50:05.132301
*/

//! The updater's own thread: it takes the game's commands and the workers' news one at a time, so
//! the rules here never race, and publishes the state after each.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use semver::Version;

use crate::check::{Offer, Status};
use crate::download::Progress;
use crate::install::PendingSetup;
use crate::schedule::{Backoff, Schedule};
use crate::state::{AutomaticChecks, Settings, SourceFailure, Stage, State, UpdateFailure};

use super::checking::{Asked, Running, failures};
use super::downloading::Ended;
use super::parts::Parts;
use super::shared::Shared;
use super::{LOG, Timers};

/// How often the clock and the newer-data flag are looked at. The computer's clock, not a long
/// timer: a check that came due while the computer slept is then made as soon as it wakes.
const TICK: Duration = Duration::from_millis(500);

/// What the thread is told.
pub enum Message {
    // By the game.
    Check,
    Install,
    Skip(Version),
    StopSkipping,
    Dismiss,
    Automatic(AutomaticChecks),
    Stop,
    // By the workers.
    Checked(Status),
    Progress(Progress),
    /// The bytes are proven and the install step begins.
    Installing,
    DownloadEnded(Ended),
}

/// Where an update stands.
pub enum Phase {
    Idle,
    Downloading { offer: Box<Offer>, progress: Option<Progress>, stage: Stage },
    Ready { version: Version },
}

/// What went wrong with an update, until dismissed or tried again.
pub enum Problem {
    Update { version: Version, page: String, reason: UpdateFailure },
    StoppedPartWay(PendingSetup),
}

pub struct Control {
    pub(super) parts: Parts,
    pub(super) shared: Arc<Shared>,
    pub(super) sender: Sender<Message>,
    pub(super) settings: Settings,
    /// What the last check found.
    pub(super) status: Option<Status>,
    /// The check under way.
    pub(super) checking: Option<Running>,
    pub(super) failed_check: Option<Vec<SourceFailure>>,
    pub(super) next_check: Schedule,
    /// The wait before a failed check for newer data is made again. While there is one, it takes
    /// the automatic schedule's place.
    pub(super) newer_retry: Option<Backoff>,
    pub(super) phase: Phase,
    pub(super) problem: Option<Problem>,
    /// The offer hidden until the next start or another version.
    pub(super) dismissed: Option<Version>,
}

impl Control {
    pub fn new(
        parts: Parts,
        shared: Arc<Shared>,
        sender: Sender<Message>,
        settings: Settings,
    ) -> Self {
        Self {
            parts,
            shared,
            sender,
            settings,
            status: None,
            checking: None,
            failed_check: None,
            next_check: Schedule::starting(now()),
            newer_retry: None,
            phase: Phase::Idle,
            problem: None,
            dismissed: None,
        }
    }

    /// Works until told to stop.
    pub fn run(mut self, messages: &Receiver<Message>) {
        let chores = std::mem::replace(&mut self.parts.chores, Box::new(|| None));
        self.problem = chores().map(Problem::StoppedPartWay);
        self.publish();
        loop {
            match messages.recv_timeout(TICK) {
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(message) => self.handle(message),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.tick();
            self.publish();
        }
    }

    fn handle(&mut self, message: Message) {
        match message {
            Message::Check => self.check(Asked::ByPlayer),
            Message::Install => self.install(),
            Message::Skip(version) => self.skip(version),
            Message::StopSkipping => self.stop_skipping(),
            Message::Dismiss => self.dismiss(),
            Message::Automatic(choice) => self.settings.automatic = choice,
            Message::Checked(status) => self.checked(status),
            Message::Progress(step) => self.progressed(step),
            Message::Installing => self.installing(),
            Message::DownloadEnded(ended) => self.download_ended(ended),
            Message::Stop => {}
        }
    }

    /// Starts the checks that are due. One that can't start now stays due.
    fn tick(&mut self) {
        if !self.may_check() {
            return;
        }
        let is_retry_due =
            self.newer_retry.as_mut().is_some_and(|wait| wait.time_left(now()).is_zero());
        if self.parts.newer_data.swap(false, Ordering::SeqCst) || is_retry_due {
            tracing::info!(target: LOG, "checking because of data from a newer version");
            return self.check(Asked::ForNewerData);
        }
        let is_wanted = self.settings.automatic == AutomaticChecks::On
            && self.parts.timers == Timers::Run
            && self.newer_retry.is_none();
        if is_wanted && self.next_check.time_left(now()).is_zero() {
            self.check(Asked::ByTimer);
        }
    }

    fn dismiss(&mut self) {
        // In the order in which the notice shows them.
        if self.failed_check.take().is_some() || self.problem.take().is_some() {
            return;
        }
        if let Some(Status::Available(offer)) = &self.status {
            self.dismissed = Some(offer.release.version.clone());
        }
    }

    fn publish(&self) {
        let state = self.state();
        let mut view = self.shared.view();
        view.state = state;
        view.failed_check.clone_from(&self.failed_check);
        if view.settings != self.settings {
            view.settings = self.settings.clone();
            view.unsaved = true;
        }
    }

    /// The one thing to show. An update under way comes first, then what went wrong with it, then
    /// an offer: a check going on behind an offer doesn't hide it.
    fn state(&self) -> State {
        match (&self.phase, &self.problem, &self.status) {
            (Phase::Downloading { offer, progress, stage }, ..) => State::Downloading {
                version: offer.release.version.clone(),
                progress: *progress,
                stage: *stage,
            },
            (Phase::Ready { version }, ..) => State::ReadyToRestart {
                version: version.clone(),
                close_within: self.parts.replacer.close_within(),
            },
            (Phase::Idle, Some(problem), _) => problem.state(),
            (Phase::Idle, None, Some(Status::Available(offer))) => State::Available {
                version: offer.release.version.clone(),
                page: offer.release.page.clone(),
                hidden: self.dismissed.as_ref() == Some(&offer.release.version),
            },
            (Phase::Idle, None, _) if self.checking.is_some() => State::Checking,
            (Phase::Idle, None, Some(status)) => self.settled(status),
            (Phase::Idle, None, None) => State::NotCheckedYet,
        }
    }

    /// The state for a check's result that isn't an offer.
    fn settled(&self, status: &Status) -> State {
        match status {
            Status::SourceBuild => State::SourceBuild,
            Status::UpToDate => {
                State::UpToDate { at: self.settings.last_check.unwrap_or_default() }
            }
            Status::NoBuild(version) => State::NoBuild { version: version.clone() },
            Status::Skipped(version) => State::Skipped { version: version.clone() },
            Status::Failed(reasons) => State::CheckFailed { reasons: failures(reasons) },
            Status::Available(_) => State::Checking,
        }
    }
}

impl Problem {
    fn state(&self) -> State {
        match self {
            Self::Update { version, page, reason } => State::InstallFailed {
                version: version.clone(),
                page: page.clone(),
                reason: reason.clone(),
            },
            Self::StoppedPartWay(setup) => State::StoppedPartWay {
                version: setup.version.clone(),
                page: setup.page.clone(),
                log: setup.log.clone(),
            },
        }
    }
}

/// Seconds since 1970 by the computer's clock, which goes on while it sleeps.
pub fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
}
