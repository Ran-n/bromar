/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:32:41.925655
+ Revised: 	2026/12/28 15:32:41.925655
*/

//! The language picked in the installer, which the game follows once.
//!
//! The installer leaves a note beside the program: the code of the language and when it was picked
//! (`packaging/windows/bromar.iss` writes it). An update leaves the old note alone, so a language
//! chosen in the game afterwards stays until somebody runs the installer again.

use crate::{Settings, Storage};
use std::fs;
use std::path::Path;

/// The installer's note, in the program's folder.
const NOTE: &str = "language.txt";

impl Storage {
    /// The same storage, for a program in this folder.
    #[must_use]
    pub fn installed_in(self, program: &Path) -> Self {
        Self { program: Some(program.to_owned()), ..self }
    }

    /// Takes the language picked in the installer, if it was picked since the last time.
    pub fn follow_installer(&self, settings: &mut Settings) {
        let Some(program) = &self.program else { return };
        // A portable copy, or one from an older installer, has no note.
        let Ok(note) = fs::read_to_string(program.join(NOTE)) else { return };
        let note = note.trim();
        let Some(language) = note.split_whitespace().next() else { return };
        if settings.installer.as_deref() != Some(note) {
            settings.language = Some(language.to_owned());
            settings.installer = Some(note.to_owned());
        }
    }
}
