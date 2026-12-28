/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:02.597046
+ Revised: 	2026/12/28 00:49:56.531398
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The verified setup is kept until the game
//! closes, then run without a window; it waits for this copy to end, installs, and opens the game
//! again.
//!
//! # What this and `packaging/windows/bromar.iss` agree on
//!
//! | Switch | Meaning |
//! | --- | --- |
//! | `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` | no window and no question |
//! | `/CURRENTUSER` or `/ALLUSERS` | the mode the copy was installed in |
//! | `/DIR=<folder>` | the folder of the running program, where the setup installs |
//! | `/LOG=<file>` | the setup's log |
//! | `/PENDING=<file>` | a note, which the setup deletes once it has finished; never passed with `/ALLUSERS` |
//! | `/WAITQUIT=60` | wait up to so many seconds for the running mark to go; past it, stop with nothing changed |
//! | `/REOPEN=window` | open the game when the setup ends, finished or not; without it, leave it closed |
//!
//! - **Running mark:** the mutex `bromar-running:<folder>`, also as `Global\bromar-running:<folder>`. The
//!   folder has its A-Z in lower case, `/` for `\`, `;` for `,` and no `/` at the end
//!   (`system/running_mark.rs`).
//! - **Setup's mark:** it holds the mutex `bromar-setup-running` while it runs.
//! - **An administrator's setup** gets `TMP` and `TEMP` in the program's folder, and the player's own as
//!   `BROMAR_USER_TMP` and `BROMAR_USER_TEMP`, to give back to the game it opens.
//! - **Left beside the program,** for the uninstaller to take: `bromar.exe.old`, `bromar.exe.new`,
//!   `bromar.exe.probe`, `bromar-update-setup*`, `bromar-update.reason` and the folder
//!   `bromar-update-temp`.
//!
//! A note still there at the next start means the setup stopped part-way. An all-users copy's setup
//! leaves no trace in the player's folders: the version then running tells from the installed-app
//! record how it went.

use std::path::{Path, PathBuf};
use std::time::Duration;

use semver::Version;

use crate::registration::InstalledFor;

/// Every setup run with no window and no question: an error ends it instead of asking.
const SILENT: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

/// How long the setup waits for the closing copy to end. It ends in a second or two; past this the
/// setup stops, changing nothing, and opens the game again.
pub const QUIT_WAIT: Duration = Duration::from_secs(60);

/// Whether the setup opens the game when it ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reopen {
    Window,
    /// It doesn't: the setup runs as another account, which would open it as theirs.
    Never,
}

impl Reopen {
    /// The setup's switch; without one it leaves the game closed.
    fn switch(self) -> Option<&'static str> {
        match self {
            Reopen::Window => Some("/REOPEN=window"),
            Reopen::Never => None,
        }
    }
}

/// One silent run of the setup.
#[derive(Debug, Clone, Copy)]
pub struct SetupRun<'a> {
    /// The folder the installed copy is in: the setup installs there, whatever it remembers.
    pub folder: &'a Path,
    /// Setup's own log, kept for a failure.
    pub log: &'a Path,
    /// The note the setup deletes when it finishes; none for an administrator's, which deletes
    /// nothing of the user's.
    pub note: Option<&'a Path>,
    pub reopen: Reopen,
    /// Said to the setup, which would otherwise look for itself, and with both an all-users record
    /// and this user's it would take its default (all users) for either copy.
    pub installed_for: InstalledFor,
}

impl SetupRun<'_> {
    /// The setup's command line. `/WAITQUIT` makes it wait for the running copy to end before it
    /// replaces anything; `/REOPEN` starts the app again when the setup ends, finished or not.
    pub fn arguments(&self) -> Vec<String> {
        let mut arguments: Vec<String> = SILENT.iter().map(|flag| (*flag).to_owned()).collect();
        arguments.push(mode_switch(self.installed_for).to_owned());
        arguments.push(format!("/DIR={}", self.folder.display()));
        arguments.push(format!("/LOG={}", self.log.display()));
        arguments.extend(self.note.map(|note| format!("/PENDING={}", note.display())));
        arguments.push(format!("/WAITQUIT={}", QUIT_WAIT.as_secs()));
        arguments.extend(self.reopen.switch().map(str::to_owned));
        arguments
    }
}

/// Setup's own switch for the mode a copy was installed in.
fn mode_switch(installed_for: InstalledFor) -> &'static str {
    match installed_for {
        InstalledFor::OneUser => "/CURRENTUSER",
        InstalledFor::AllUsers => "/ALLUSERS",
    }
}

/// The note's name in the download folder. Not a download's name, so the age-based clean-up
/// leaves it: it is read and deleted at the next start.
pub const PENDING_NOTE: &str = "bromar-setup-pending.txt";

/// What the note says: which version the setup was installing, its release page, and its log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSetup {
    pub version: Version,
    pub page: String,
    pub log: PathBuf,
}

impl PendingSetup {
    /// One line each: version, page, log. A forge's page with a line break in it would shift the
    /// lines, so control characters are left out of it.
    pub fn to_text(&self) -> String {
        let page: String = self.page.chars().filter(|c| !c.is_control()).collect();
        format!("{}\n{page}\n{}\n", self.version, self.log.display())
    }

    /// The note read back; `None` for anything else, which the caller logs and deletes.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim);
        let version = Version::parse(lines.next()?).ok()?;
        let page = lines.next().filter(|page| page.starts_with("https://"))?.to_owned();
        let log = PathBuf::from(lines.next().filter(|log| !log.is_empty())?);
        Some(Self { version, page, log })
    }
}

/// The setup's download name in the download folder; downloads' age-based clean-up removes it
/// later.
pub fn staged_setup_name(version: &Version) -> String {
    format!("{}setup-{version}.exe", super::DOWNLOAD_PREFIX)
}

/// Whether `name` is one [`staged_setup_name`] gives.
pub fn is_staged_setup(name: &str) -> bool {
    name.strip_prefix(super::DOWNLOAD_PREFIX)
        .is_some_and(|rest| rest.starts_with("setup-") && rest.ends_with(".exe"))
}

/// The log of an all-users copy's setup, in the program's own folder: an administrator's file never
/// goes to the user's download folder, which another program could turn into a link.
pub const ADMIN_LOG: &str = "bromar-update-setup.log";

/// Where an administrator's setup unpacks itself, in the program's own folder: in the user's Temp,
/// any program of theirs could put another folder in its place.
pub const ADMIN_TEMP: &str = "bromar-update-temp";

/// Its log's name, beside it.
pub fn setup_log_name(version: &Version) -> String {
    format!("{}setup-{version}.log", super::DOWNLOAD_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_with_a_line_break_cant_shift_the_note() {
        let pending = PendingSetup {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0\nC:\\elsewhere.log".to_owned(),
            log: PathBuf::from(r"C:\cache\setup.log"),
        };
        let read = PendingSetup::parse(&pending.to_text()).unwrap();
        assert_eq!(read.log, PathBuf::from(r"C:\cache\setup.log"));
        assert_eq!(read.page, "https://example.invalid/v1.2.0C:\\elsewhere.log");
    }

    #[test]
    fn the_setup_runs_silent_into_the_running_folder_and_reopens_the_app() {
        let run = SetupRun {
            folder: Path::new(r"C:\Users\x\AppData\Local\Programs\bromar"),
            log: Path::new(r"C:\cache\updates\setup.log"),
            note: Some(Path::new(r"C:\cache\updates\bromar-setup-pending.txt")),
            reopen: Reopen::Window,
            installed_for: InstalledFor::OneUser,
        };
        assert_eq!(
            run.arguments(),
            [
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/CURRENTUSER",
                r"/DIR=C:\Users\x\AppData\Local\Programs\bromar",
                r"/LOG=C:\cache\updates\setup.log",
                r"/PENDING=C:\cache\updates\bromar-setup-pending.txt",
                "/WAITQUIT=60",
                "/REOPEN=window",
            ]
        );
        let other = SetupRun { installed_for: InstalledFor::AllUsers, ..run }.arguments();
        assert_eq!(other[3], "/ALLUSERS");
    }

    #[test]
    fn an_administrators_setup_names_no_note_and_may_leave_the_app_closed() {
        let folder = Path::new(r"C:\Program Files\Bromar");
        let run = SetupRun {
            folder,
            log: &folder.join(ADMIN_LOG),
            note: None,
            reopen: Reopen::Never,
            installed_for: InstalledFor::AllUsers,
        };
        let arguments = run.arguments();
        assert!(!arguments.iter().any(|argument| argument.starts_with("/PENDING") || argument.starts_with("/REOPEN")));
        assert!(
            arguments.contains(&r"/LOG=C:\Program Files\Bromar\bromar-update-setup.log".to_owned())
        );
    }

    #[test]
    fn the_note_reads_back_what_was_written() {
        let note = PendingSetup {
            version: Version::parse("1.2.0").unwrap(),
            page: "https://github.com/Ran-n/bromar/releases/tag/v1.2.0".to_owned(),
            log: PathBuf::from(r"C:\cache\updates\bromar-update-setup-1.2.0.log"),
        };
        assert_eq!(PendingSetup::parse(&note.to_text()), Some(note.clone()));
        assert_eq!(PendingSetup::parse(&note.to_text().replace('\n', "\r\n")), Some(note));
    }

    #[test]
    fn a_damaged_note_is_not_read() {
        for text in [
            "",
            "1.2.0",
            "not a version\nhttps://x\nlog",
            "1.2.0\nhttp://plain\nlog",
            "1.2.0\nhttps://x\n",
        ] {
            assert_eq!(PendingSetup::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_setup_and_its_log_are_cleaned_like_downloads() {
        let version = Version::parse("1.2.0").unwrap();
        assert_eq!(staged_setup_name(&version), "bromar-update-setup-1.2.0.exe");
        assert!(is_staged_setup(&staged_setup_name(&version)));
        assert!(!is_staged_setup(&setup_log_name(&version)) && !is_staged_setup(ADMIN_LOG));
        assert_eq!(setup_log_name(&version), "bromar-update-setup-1.2.0.log");
        assert!(!PENDING_NOTE.starts_with(super::super::DOWNLOAD_PREFIX));
    }
}
