/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:17.418286
+ Revised: 	2026/12/28 00:50:02.131842
*/

//! Replacing a program file. The swap order is in [`crate::swap`]: the copy first, then the old
//! program aside, so a failure never leaves the app without a program.

use std::io;
use std::path::{Path, PathBuf};

use crate::system::swap::{StdOps, swap_in};

/// Puts `new_program` in place of `program`, after `verify` has checked the copy beside it. On Unix
/// the new file is made executable (755) first. Returns where the old program was moved to; the
/// caller decides when it goes (see [`schedule_removal`]).
pub fn replace_program(
    program: &Path,
    new_program: &Path,
    verify: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new_program, std::fs::Permissions::from_mode(0o755))?;
    }
    swap_in(program, new_program, &StdOps, verify)
}

/// Deletes `path` once the process that holds it has exited. On Windows a running `.exe` can't be
/// deleted, but it can be renamed; the crate renames it out of the way and a short-lived helper
/// deletes it after this process ends. The running program is the one holding its own old copy.
pub fn schedule_removal(path: &Path) -> io::Result<()> {
    self_replace::self_delete_at(path)
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// Names the new program for the child, which is this test program run again as a scratch copy.
    const CHILD_VAR: &str = "BROMAR_TEST_REPLACE_WITH";

    /// A child process replaces its own executable; afterwards the file holds the new bytes.
    #[test]
    fn a_child_process_replaces_its_own_program() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("child.exe");
        std::fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        let new_program = folder.path().join("new-program");
        std::fs::write(&new_program, b"the new version").unwrap();
        let name = "system::replace::tests::the_childs_part";
        let status = Command::new(&program)
            .args([name, "--exact", "--ignored"])
            .env(CHILD_VAR, &new_program)
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(std::fs::read(&program).unwrap(), b"the new version");
    }

    #[test]
    #[ignore = "replaces the program it runs in: only the test above runs it, in a scratch copy"]
    fn the_childs_part() {
        let Some(new_program) = std::env::var_os(CHILD_VAR) else { return };
        let program = std::env::current_exe().unwrap();
        let aside = replace_program(&program, Path::new(&new_program), &|_| Ok(())).unwrap();
        schedule_removal(&aside).unwrap();
    }
}
