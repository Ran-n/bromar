/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:29.407949
+ Revised: 	2026/12/28 00:50:04.945056
*/

//! When a check may start, what its answer changes, and the skipped version.

use std::panic::{AssertUnwindSafe, catch_unwind};

use semver::Version;

use crate::check::{Status, check};
use crate::release::ReleaseError;
use crate::schedule::{Backoff, Outcome};
use crate::source::forge_sources;
use crate::state::SourceFailure;

use super::LOG;
use super::control::{Control, Message, Phase, now};

/// Who wanted a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// Only this one's failure is told beside the state.
    ByPlayer,
    ByTimer,
    /// Data from a newer version was met: a skipped or hidden version is offered too.
    ForNewerData,
}

/// The check under way.
pub struct Running {
    asked: Asked,
    /// The skipped version it was given.
    skipped: Option<Version>,
}

type Reasons = Vec<(String, ReleaseError)>;

/// Every source named with the same reason: no check could be made at all.
fn all_crashed() -> Reasons {
    ["GitHub", "GitLab"].map(|name| (name.to_owned(), ReleaseError::Crashed)).to_vec()
}

pub fn failures(reasons: &[(String, ReleaseError)]) -> Vec<SourceFailure> {
    let failure = |(source, reason): &(String, ReleaseError)| SourceFailure {
        source: source.clone(),
        reason: reason.clone(),
    };
    reasons.iter().map(failure).collect()
}

pub fn crashed() -> Vec<SourceFailure> {
    failures(&all_crashed())
}

impl Control {
    /// Not while another check runs, nor during an update: a download owns the updater until it
    /// ends.
    pub(super) fn may_check(&self) -> bool {
        self.checking.is_none() && matches!(self.phase, Phase::Idle)
    }

    pub(super) fn check(&mut self, asked: Asked) {
        if !self.may_check() {
            tracing::info!(target: LOG, ?asked, "a check was asked for while another or a download ran");
            return;
        }
        let skipped = if asked == Asked::ForNewerData {
            self.dismissed = None;
            None
        } else {
            self.settings.skipped.clone()
        };
        self.checking = Some(Running { asked, skipped: skipped.clone() });
        let sources = forge_sources(self.parts.check_http.clone(), &self.parts.sources);
        let (want, current, sender) =
            (self.parts.want, self.parts.current.clone(), self.sender.clone());
        // A check still running when the game closes is left alone: it only reads.
        let spawned =
            std::thread::Builder::new().name("bromar-update".to_owned()).spawn(move || {
                let status = catch_unwind(AssertUnwindSafe(|| {
                    check(want, &current, skipped.as_ref(), &sources)
                }))
                .unwrap_or_else(|_| Status::Failed(all_crashed()));
                if sender.send(Message::Checked(status)).is_err() {
                    tracing::debug!(target: LOG, "the updater stopped before its check ended");
                }
            });
        if let Err(error) = spawned {
            tracing::error!(target: LOG, %error, "could not start the check");
            self.checked(Status::Failed(all_crashed()));
        }
    }

    pub(super) fn checked(&mut self, status: Status) {
        let Some(Running { asked, skipped }) = self.checking.take() else { return };
        if asked != Asked::ForNewerData && skipped != self.settings.skipped {
            tracing::info!(target: LOG, "the skipped version changed during the check; checking again");
            return self.check(asked);
        }
        // Only a check for newer data that got an answer settles it; any other leaves it pending.
        if asked == Asked::ForNewerData {
            let failed = matches!(status, Status::Failed(_));
            self.newer_retry = failed.then(|| Backoff::after_failure(self.newer_retry, now()));
        }
        self.next_check.check_ended(outcome(&status), now());
        match status {
            Status::Failed(reasons) => self.check_failed(reasons, asked),
            status => {
                tracing::info!(target: LOG, found = %name(&status), "update check finished");
                self.failed_check = None;
                self.settings.last_check = Some(now());
                self.status = Some(status);
            }
        }
    }

    fn check_failed(&mut self, reasons: Reasons, asked: Asked) {
        tracing::warn!(target: LOG, ?reasons, "update check failed");
        if asked == Asked::ByPlayer {
            self.failed_check = Some(failures(&reasons));
        }
        // It never removes what an earlier one found.
        if !matches!(
            self.status,
            Some(Status::Available(_) | Status::Skipped(_) | Status::NoBuild(_))
        ) {
            self.status = Some(Status::Failed(reasons));
        }
    }

    pub(super) fn skip(&mut self, version: Version) {
        if matches!(&self.status, Some(Status::Available(offer)) if offer.release.version <= version)
        {
            self.status = Some(Status::Skipped(version.clone()));
        }
        self.settings.skipped = Some(version);
    }

    /// The line that it is skipped goes now: a check that fails would leave it, with nothing to
    /// undo it.
    pub(super) fn stop_skipping(&mut self) {
        self.settings.skipped = None;
        if matches!(self.status, Some(Status::Skipped(_))) {
            self.status = None;
        }
        self.check(Asked::ByPlayer);
    }
}

/// For the log: an offer's addresses say nothing there.
fn name(status: &Status) -> String {
    match status {
        Status::Available(offer) => format!("{} is available", offer.release.version),
        status => format!("{status:?}"),
    }
}

/// A failure, or a release still going up, is asked about again sooner.
fn outcome(status: &Status) -> Outcome {
    match status {
        Status::Failed(_) | Status::NoBuild(_) => Outcome::Unsettled,
        _ => Outcome::Answered,
    }
}
