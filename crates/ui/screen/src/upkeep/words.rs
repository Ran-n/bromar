/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:57.391425
+ Revised: 	2026/12/28 01:01:57.391425
*/

//! What to say about newer versions.

use crate::games::ago;
use bromar_language::Text as Words;
use bromar_ui_shared::Speech;
use bromar_ui_shared::upkeep::Upkeep;
use bromar_updater::{
    DiskReason, HttpError, Progress, ReleaseError, SourceFailure, Stage, State, UpdateFailure,
};
use std::time::{Duration, SystemTime};

const MEGABYTE: u64 = 1024 * 1024;

/// What the notice says, if there is anything to say.
pub fn notice(speech: Speech, (upkeep, fetched): (&Upkeep, Option<Progress>)) -> Option<String> {
    let busy = matches!(upkeep.state, State::Downloading { .. } | State::ReadyToRestart { .. });
    if let Some(failed) = upkeep.failed.as_ref().filter(|_| !busy) {
        return Some(check_failed(speech, failed));
    }
    match &upkeep.state {
        State::Available { version, hidden: false, .. } => {
            return Some(speech.say_with(Words::Available, &[version]));
        }
        State::Downloading { version, stage: Stage::Fetching, .. } => {
            return Some(fetching(speech, &version.to_string(), fetched));
        }
        State::Downloading { version, .. } => {
            return Some(speech.say_with(Words::Installing, &[version]));
        }
        State::ReadyToRestart { version, .. } => {
            return Some(speech.say_with(Words::Installed, &[version]));
        }
        State::InstallFailed { version, reason, .. } => {
            return Some(speech.say_with(install_failed(reason), &[version]));
        }
        State::StoppedPartWay { version, .. } => {
            return Some(speech.say_with(Words::PartWay, &[version]));
        }
        _ => {}
    }
    if let Some(version) = &upkeep.missed {
        return Some(speech.say_with(Words::NotInPlace, &[version]));
    }
    upkeep.arrived.as_ref().map(|version| speech.say_with(Words::Arrived, &[version]))
}

/// How far a download is.
pub fn fetching(speech: Speech, version: &str, fetched: Option<Progress>) -> String {
    let far = match fetched {
        None => String::new(),
        Some(Progress::Percent(percent)) => speech.say_with(Words::Percent, &[&percent]),
        Some(Progress::Bytes(bytes)) => speech.say_with(Words::Megabytes, &[&(bytes / MEGABYTE)]),
    };
    speech.say_with(Words::Fetching, &[&version, &far])
}

/// The line in the settings.
pub fn standing(speech: Speech, state: &State, last_check: Option<u64>) -> String {
    match state {
        State::SourceBuild => speech.say(Words::BySource).to_owned(),
        State::Checking => speech.say(Words::Checking).to_owned(),
        State::NotCheckedYet => last_checked(speech, last_check),
        State::UpToDate { at } => {
            speech.say_with(Words::UpToDate, &[&since(speech, u64::try_from(*at).unwrap_or(0))])
        }
        State::Available { version, .. } => speech.say_with(Words::Available, &[version]),
        State::NoBuild { version } => speech.say_with(Words::NoBuild, &[version]),
        State::Skipped { version } => speech.say_with(Words::Skipped, &[version]),
        State::CheckFailed { reasons } => check_failed(speech, reasons),
        State::Downloading { version, progress, stage: Stage::Fetching } => {
            fetching(speech, &version.to_string(), *progress)
        }
        State::Downloading { version, .. } => speech.say_with(Words::Installing, &[version]),
        State::ReadyToRestart { version, .. } => speech.say_with(Words::Installed, &[version]),
        State::InstallFailed { version, reason, .. } => {
            speech.say_with(install_failed(reason), &[version])
        }
        State::StoppedPartWay { version, .. } => speech.say_with(Words::PartWay, &[version]),
    }
}

/// When the last check was, before the first one of this run.
fn last_checked(speech: Speech, at: Option<u64>) -> String {
    match at {
        Some(at) => speech.say_with(Words::LastChecked, &[&since(speech, at)]),
        None => speech.say(Words::NotChecked).to_owned(),
    }
}

/// How long ago a moment was, given in seconds since 1970.
fn since(speech: Speech, at: u64) -> String {
    let then = SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(at));
    ago(speech, then.unwrap_or(SystemTime::UNIX_EPOCH))
}

fn check_failed(speech: Speech, reasons: &[SourceFailure]) -> String {
    let each = |failure: &SourceFailure| {
        let words = match failure.reason {
            ReleaseError::Http(HttpError::Timeout) => Words::NoAnswer,
            ReleaseError::Http(
                HttpError::HostNotFound | HttpError::ConnectionFailed | HttpError::Tls,
            ) => Words::NoWay,
            _ => Words::OddAnswer,
        };
        speech.say_with(words, &[&failure.source])
    };
    let reasons: Vec<_> = reasons.iter().map(each).collect();
    speech.say_with(Words::CheckFailed, &[&reasons.join(" ")])
}

const fn install_failed(reason: &UpdateFailure) -> Words {
    match reason {
        UpdateFailure::Network(_)
        | UpdateFailure::Stalled
        | UpdateFailure::TookTooLong
        | UpdateFailure::Truncated
        | UpdateFailure::Interrupted => Words::BrokeOff,
        UpdateFailure::Unreadable
        | UpdateFailure::Checksum
        | UpdateFailure::NotSigned
        | UpdateFailure::TooLarge => Words::NotTrusted,
        UpdateFailure::Disk(DiskReason::Full)
        | UpdateFailure::Replace { reason: DiskReason::Full, .. } => Words::DiskFull,
        UpdateFailure::NoPermission => Words::NoPermission,
        UpdateFailure::Disk(_)
        | UpdateFailure::Replace { .. }
        | UpdateFailure::Administrator(_) => Words::NotInPlace,
    }
}
