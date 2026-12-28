/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:00.512888
+ Revised: 	2026/12/28 00:49:50.472052
*/

//! This copy of the game: whether the installer put it in place and for whom, how a verified
//! download replaces it, and what the administrator's run does. The rules are in [`crate::install`]
//! and [`crate::registration`]; here they meet the real program, registry and folders.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use semver::Version;

use crate::debug;
use crate::install::{PendingSetup, Replacer, clean_leftovers};
use crate::registration::{
    InstalledFor, installed_for, is_behind_its_program, is_installed_copy, sync_registration,
};
use crate::system;
use crate::target::{Form, current_version};

mod helper;
mod record;
mod replacer;
mod setup;

pub use helper::run_helper;

use record::WindowsRecord;
use replacer::{MoveOnto, SelfReplace};
use setup::{Now, RunSetup};

const LOG: &str = "bromar::update";

/// Whether this copy was put in place by the installer, for one person or for everyone. Reads the
/// registry; a record that can't be read counts as none.
#[must_use]
pub fn is_installed() -> bool {
    std::env::current_exe().is_ok_and(|program| whom_for(&program).is_some())
}

/// Whom the program is installed for, when it is the copy the installer put in place. This, not
/// whether its folder can be written, decides how it updates: an all-users copy always through the
/// administrator's run.
fn whom_for(program: &Path) -> Option<InstalledFor> {
    installed_for(program.parent()?, &WindowsRecord::per_user(), &WindowsRecord::all_users())
}

/// The running copy, as the updater works with it.
pub struct ThisCopy {
    /// Read before any swap, so it still names the program after one. Empty when unknown.
    pub program: PathBuf,
    /// The person it is installed for; `None` for a portable copy.
    installed: Option<InstalledFor>,
    /// A program that stands in for the real one in a debug build's tests.
    scratch: Option<PathBuf>,
}

impl ThisCopy {
    /// Looks the running program up.
    pub fn find() -> Self {
        let scratch = debug::value(debug::REPLACE_VAR).map(PathBuf::from);
        let program = scratch.clone().unwrap_or_else(|| {
            std::env::current_exe().unwrap_or_else(|error| {
                tracing::warn!(target: LOG, %error, "the program's own path is unknown; updates are refused");
                PathBuf::new()
            })
        });
        let installed = if scratch.is_none() { whom_for(&program) } else { None };
        Self { program, installed, scratch }
    }

    /// What it updates from: the setup when the installer put it in place, so the shortcuts and the
    /// uninstaller are renewed too; the portable program otherwise.
    pub fn form(&self) -> Form {
        if self.installed.is_some() { Form::Setup } else { Form::Portable }
    }

    /// How a verified download is put in place.
    pub fn replacer(&self, downloads: &Path) -> Arc<dyn Replacer> {
        let program = self.program.clone();
        match (&self.scratch, self.installed) {
            (Some(target), _) => Arc::new(MoveOnto { target: target.clone() }),
            (None, Some(whom)) => Arc::new(RunSetup::new(program, whom, downloads.to_owned())),
            (None, None) => Arc::new(SelfReplace {
                program,
                run: system::run_elevated,
                schedule: system::schedule_removal,
            }),
        }
    }

    /// The work of every start: reads what an update's setup left (the answer is one that stopped
    /// part-way), clears old downloads and copies, and corrects the installed-app record.
    pub fn chores(&self, downloads: &Path) -> Option<PendingSetup> {
        // The scratch program stands for one person's installed copy where a setup's note is read.
        let whom =
            if self.scratch.is_some() { Some(InstalledFor::OneUser) } else { self.installed };
        let now = Now {
            running: &current_version(),
            record_is_current: &|| self.record_is_current(),
            installed: self.program.parent().zip(whom),
        };
        let stopped = setup::failed_setup(downloads, &now);
        let deleted = clean_leftovers(downloads, SystemTime::now());
        if deleted > 0 {
            tracing::info!(target: LOG, deleted, "old update downloads deleted");
        }
        if !self.program.as_os_str().is_empty() {
            system::remove_leftovers(&self.program);
            self.correct_record();
        }
        stopped
    }

    /// One person's record only: everyone's needs an administrator, whose run writes it.
    fn correct_record(&self) {
        let Some(folder) = self.program.parent() else { return };
        match sync_registration(&WindowsRecord::per_user(), folder, &|| Ok(current_version())) {
            Ok(outcome) => tracing::debug!(target: LOG, ?outcome, "installed-app record checked"),
            Err(error) => tracing::warn!(target: LOG, %error, "installed-app record not updated"),
        }
    }

    /// Whether the installed-app record names this program's folder and the running version. A
    /// record that can't be read, or that names another folder, doesn't.
    fn record_is_current(&self) -> bool {
        let Some(folder) = self.program.parent() else { return false };
        let record = match self.installed {
            Some(InstalledFor::AllUsers) => WindowsRecord::all_users(),
            _ => WindowsRecord::per_user(),
        };
        is_current(&record, folder, &current_version()).unwrap_or_else(|error| {
            tracing::warn!(target: LOG, %error, "the installed-app record couldn't be read");
            false
        })
    }
}

fn is_current(record: &WindowsRecord, folder: &Path, running: &Version) -> Result<bool, String> {
    Ok(is_installed_copy(record, folder)? && !is_behind_its_program(record, folder, running)?)
}
