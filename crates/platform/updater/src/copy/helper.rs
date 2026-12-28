/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:36:59.866847
+ Revised: 	2026/12/28 00:49:48.650303
*/

//! The administrator's run, `bromar --replace-installed <download>`, handled in `main` before any
//! window or log file. Everything it trusts comes from its own environment and the built-in release
//! keys: the program is this executable, the folder is the download's own (refused if it is a
//! link), and the download is accepted only through its signature. Its exit code, and the note it
//! leaves in the program's folder, are the report (see [`crate::install`]).

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::install::{
    HelperPorts, REPLACE_FLAG, Reopen, Scene, SetupLauncher, Trust, replace_from,
};
use crate::signature::built_in_keys;
use crate::system;
use crate::target::{Build, build, current_version};

use super::record::WindowsRecord;

/// Starts a verified setup detached: it outlives this run.
struct DetachedSetup;

impl SetupLauncher for DetachedSetup {
    fn launch(&self, program: &Path, arguments: &[String], temp: &Path) -> io::Result<()> {
        system::launch_detached_unpacking_in(temp, program, arguments)
    }
}

/// The exit code for a call the helper refused before it started. Not a usage error's 2, so the two
/// can be told apart.
const EXIT_BAD_ARGUMENTS: u8 = 1;

/// Does the administrator's part of an update when `arguments` (without the program's name) ask for
/// it, and gives the code to end with. `None` for any other start of the game. Call it first in
/// `main`: it may run as another account, so nothing of this person's may be opened before it.
#[must_use]
pub fn run_helper(arguments: impl IntoIterator<Item = OsString>) -> Option<ExitCode> {
    helper_code(arguments).map(ExitCode::from)
}

fn helper_code(arguments: impl IntoIterator<Item = OsString>) -> Option<u8> {
    let mut arguments = arguments.into_iter();
    if arguments.next()? != REPLACE_FLAG {
        return None;
    }
    let result = match (arguments.next(), arguments.next()) {
        (Some(download), None) => replace(&PathBuf::from(download)),
        _ => Err(format!("{REPLACE_FLAG} takes one download")),
    };
    Some(result.unwrap_or_else(|message| {
        tracing::error!(target: "bromar::update", %message, "the administrator step didn't start");
        EXIT_BAD_ARGUMENTS
    }))
}

fn replace(download: &Path) -> Result<u8, String> {
    let Build::Release(target) = build() else {
        return Err("this copy wasn't built as a release, so it doesn't replace itself".to_owned());
    };
    let program = std::env::current_exe()
        .map_err(|error| format!("the program's own path is unknown: {error}"))?;
    // The folder the download sits in, not this account's own: approving the prompt with another
    // administrator's password runs the helper as that account, whose folders aren't the user's.
    // The signature with the built-in keys is what makes the file trusted; the folder rules only
    // keep the helper to plain files that aren't links.
    let folder = download.parent().ok_or("the download has no folder")?;
    let (keys, current) = (built_in_keys(), current_version());
    let record = WindowsRecord::all_users();
    let scene = Scene { program: &program, folder };
    let trust = Trust { keys: &keys, current: &current, target };
    // Explorer opens an all-users copy again as whoever this run is, so not when another
    // administrator's password approved it.
    let reopen = if system::runs_as_shell_owner() { Reopen::Window } else { Reopen::Never };
    let ports =
        HelperPorts { ops: &system::StdOps, record: &record, setup: &DetachedSetup, reopen };
    let code = replace_from(download, &scene, &trust, &ports).code();
    Ok(u8::try_from(code).unwrap_or(EXIT_BAD_ARGUMENTS))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(arguments: &[&str]) -> Option<u8> {
        helper_code(arguments.iter().map(OsString::from))
    }

    #[test]
    fn an_ordinary_start_is_not_the_helpers() {
        assert_eq!(code(&[]), None);
        assert_eq!(code(&["--version"]), None);
        assert_eq!(code(&["save.bromar", REPLACE_FLAG]), None, "only as the first argument");
    }

    #[test]
    fn refused_arguments_exit_one() {
        assert_eq!(code(&[REPLACE_FLAG]), Some(1));
        assert_eq!(code(&[REPLACE_FLAG, "a", "b"]), Some(1));
        assert_eq!(code(&[REPLACE_FLAG, "bromar-update-1"]), Some(1), "a copy built from source");
    }
}
