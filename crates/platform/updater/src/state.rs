/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:03.930387
+ Revised: 	2026/12/28 00:50:00.039061
*/

//! What the game sees of the updater: one state at a time, the choices to keep, and why something
//! failed, all as kinds to translate.

use std::path::PathBuf;
use std::time::Duration;

use semver::Version;

use crate::download::{DownloadError, Progress};
use crate::http::HttpError;
use crate::install::{HelperReason, InstallError};
use crate::release::ReleaseError;
use crate::signature::SignatureError;
use crate::trouble::DiskReason;

/// Where things stand. `page` is the release's web page, for a download by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Built from source: it never checks and never updates itself.
    SourceBuild,
    NotCheckedYet,
    Checking,
    /// `at`: seconds since 1970, by this computer's clock.
    UpToDate {
        at: i64,
    },
    /// `hidden` once the player closed the notice ([`super::Updater::dismiss`]): settings still
    /// offer it.
    Available {
        version: Version,
        page: String,
        hidden: bool,
    },
    /// Newer, but this system's files aren't there (yet).
    NoBuild {
        version: Version,
    },
    /// The player chose not to hear about it.
    Skipped {
        version: Version,
    },
    /// No source answered; each one's reason, in the order they are asked.
    CheckFailed {
        reasons: Vec<SourceFailure>,
    },
    /// `progress` is `None` until the first bytes come, and again while installing.
    Downloading {
        version: Version,
        progress: Option<Progress>,
        stage: Stage,
    },
    /// Close the game and call [`super::Updater::restart`]. With `close_within`, a setup is already
    /// waiting and gives up that long after this state came.
    ReadyToRestart {
        version: Version,
        close_within: Option<Duration>,
    },
    InstallFailed {
        version: Version,
        page: String,
        reason: UpdateFailure,
    },
    /// An earlier update's setup didn't finish; `log` is the file where it wrote why.
    StoppedPartWay {
        version: Version,
        page: String,
        log: PathBuf,
    },
}

/// Inside a download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// The bytes are coming and being checked. Cancel works.
    Fetching,
    /// The new version is being put in place, which can't be cancelled. Windows may be asking for
    /// permission.
    Installing,
}

/// One source and why it gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFailure {
    /// `GitHub` or `GitLab`.
    pub source: String,
    pub reason: ReleaseError,
}

/// Whether the updater looks for new versions by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutomaticChecks {
    #[default]
    On,
    Off,
}

/// What the game keeps between runs. The updater changes its own copy and hands it back
/// ([`super::Updater::changed_settings`]); it never saves anything.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settings {
    pub automatic: AutomaticChecks,
    /// The last check that got an answer, in seconds since 1970. Only to be shown.
    pub last_check: Option<i64>,
    /// This version and older ones aren't offered.
    pub skipped: Option<Version>,
}

/// No version is written longer than this.
const LONGEST_VERSION: usize = 64;

impl Settings {
    /// The skipped version as read from a settings file; anything that isn't a version is none.
    #[must_use]
    pub fn skipped_from(text: &str) -> Option<Version> {
        (text.len() <= LONGEST_VERSION).then(|| Version::parse(text.trim()).ok()).flatten()
    }
}

/// Why an update wasn't installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateFailure {
    Network(HttpError),
    /// The release's checksum or signature file can't be read.
    Unreadable,
    /// The download isn't what the checksum says.
    Checksum,
    /// The download isn't signed with the game's release key, for this version.
    NotSigned,
    TooLarge,
    /// Nothing came for a minute.
    Stalled,
    /// It took more than half an hour.
    TookTooLong,
    /// The connection broke before the end.
    Truncated,
    /// Something inside the updater stopped; the log says more.
    Interrupted,
    /// The download couldn't be saved.
    Disk(DiskReason),
    /// The game couldn't be replaced at `program`.
    Replace {
        program: PathBuf,
        reason: DiskReason,
    },
    /// Windows asked for an administrator's permission and it wasn't given.
    NoPermission,
    /// The administrator's step refused or failed. `None`: it didn't say why.
    Administrator(Option<HelperReason>),
}

impl UpdateFailure {
    /// `None` when it was cancelled, which is no failure.
    pub(crate) fn of_download(error: &DownloadError) -> Option<Self> {
        Some(match error {
            DownloadError::Cancelled => return None,
            DownloadError::Http(error) => Self::Network(error.clone()),
            DownloadError::BadChecksumFile
            | DownloadError::Signature(SignatureError::Unreadable(_)) => Self::Unreadable,
            DownloadError::Signature(_) => Self::NotSigned,
            DownloadError::ChecksumMismatch => Self::Checksum,
            DownloadError::TooLarge => Self::TooLarge,
            DownloadError::Stalled => Self::Stalled,
            DownloadError::TookTooLong => Self::TookTooLong,
            DownloadError::Truncated => Self::Truncated,
            DownloadError::Interrupted => Self::Interrupted,
            DownloadError::Disk(trouble) => Self::Disk(trouble.reason),
        })
    }

    /// `None` when it was cancelled.
    pub(crate) fn of_install(error: &InstallError, program: &std::path::Path) -> Option<Self> {
        Some(match error {
            InstallError::Cancelled => return None,
            InstallError::Replace(trouble) => {
                Self::Replace { program: program.to_owned(), reason: trouble.reason }
            }
            InstallError::NoPermission => Self::NoPermission,
            InstallError::Administrator { reason, .. } => Self::Administrator(*reason),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skipped_version_is_read_only_when_it_is_one() {
        assert_eq!(Settings::skipped_from(" 1.2.3\n"), Some(Version::new(1, 2, 3)));
        assert_eq!(Settings::skipped_from("soon"), None);
        assert_eq!(Settings::skipped_from(&format!("1.2.3-{}", "a".repeat(80))), None);
    }

    #[test]
    fn a_wrong_signature_and_an_unreadable_one_are_told_apart() {
        let of = |error| UpdateFailure::of_download(&DownloadError::Signature(error));
        assert_eq!(of(SignatureError::Unreadable("x".to_owned())), Some(UpdateFailure::Unreadable));
        for error in [
            SignatureError::NotSigned,
            SignatureError::WrongStatement,
            SignatureError::NotForThisFile,
        ] {
            assert_eq!(of(error), Some(UpdateFailure::NotSigned));
        }
    }

    #[test]
    fn cancelling_is_no_failure() {
        assert_eq!(UpdateFailure::of_download(&DownloadError::Cancelled), None);
        assert_eq!(
            UpdateFailure::of_install(&InstallError::Cancelled, std::path::Path::new("")),
            None
        );
    }
}
