/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.175545
+ Revised: 	2026/12/27 21:30:49.175545
*/

//! Remembers the language on this computer. Games are not saved yet.

use std::path::{Path, PathBuf};
use std::{fs, io};

const LANGUAGE: &str = "language.txt";

/// The folder with the person's choices.
#[derive(Clone, Debug)]
pub struct Storage(PathBuf);

impl Storage {
    /// The usual folder for the person signed in, if the system names one.
    #[must_use]
    pub fn of_this_user() -> Option<Self> {
        let folders = directories::ProjectDirs::from("", "", "Bromar")?;
        Some(Self::at(folders.data_dir()))
    }

    /// Another folder, for trying things out.
    #[must_use]
    pub fn at(folder: &Path) -> Self {
        Self(folder.to_owned())
    }

    /// The code of the language once chosen, or else that of the system, such as `gl-ES`.
    #[must_use]
    pub fn language(&self) -> String {
        let chosen = fs::read_to_string(self.0.join(LANGUAGE));
        chosen.unwrap_or_else(|_| sys_locale::get_locale().unwrap_or_default()).trim().to_owned()
    }

    /// Remembers the code of a language.
    ///
    /// # Errors
    /// When the disk refuses.
    pub fn remember_language(&self, code: &str) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        fs::write(self.0.join(LANGUAGE), code)
    }
}
