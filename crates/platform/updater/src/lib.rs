/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:02.775709
+ Revised: 	2026/12/28 00:49:56.981756
*/

//! The in-game updater, without anything on the screen.
//!
//! [`Updater::start`] gives a handle that a game loop can ask every frame: [`Updater::state`] says
//! what to show, and each command returns at once. A release build asks GitHub and GitLab for the
//! latest release at the same time, offers the newest version that has a build for it, checks the
//! release's signed statement and checksum before one byte of the program is downloaded, checks the
//! bytes as they arrive, and then puts the new version in place: a portable copy swaps its program,
//! an installed one runs the release's setup (what the two agree on is in `install/setup.rs`).
//!
//! `main` calls [`run_helper`] before anything else. Nothing here is written for the player to
//! read: states and reasons are kinds to translate, and `Display` texts are English for the log.

#![deny(unsafe_code)]

mod check;
mod copy;
mod debug;
mod download;
mod http;
mod install;
mod registration;
mod release;
mod schedule;
pub mod signature;
mod source;
mod state;
mod system;
mod target;
#[cfg(test)]
mod test_forge;
mod trouble;
mod updater;

pub use semver::Version;

pub use copy::{is_installed, run_helper};
pub use download::Progress;
pub use http::HttpError;
pub use install::HelperReason;
pub use release::ReleaseError;
pub use state::{AutomaticChecks, Settings, SourceFailure, Stage, State, UpdateFailure};
pub use target::{
    APP, APP_DISPLAY, Build, Form, Target, asset_name, build, checksum_name, current_version,
    signature_name,
};
pub use trouble::DiskReason;
pub use updater::{Options, Restart, Timers, Updater, report_newer_data};

/// The system this copy was released for, such as `windows-x86_64`; `None` when it was built from
/// source, which never updates itself.
#[must_use]
pub fn release_target() -> Option<&'static str> {
    match build() {
        Build::Release(target) => Some(target.key()),
        Build::Source => None,
    }
}
