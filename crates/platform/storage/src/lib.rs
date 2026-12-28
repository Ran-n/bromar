/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.175545
+ Revised: 	2026/12/28 15:32:41.967578
*/

//! Keeps games and choices on this computer.
//!
//! What is inside a game's text is the business of `bromar-save`. Files are written beside the
//! old ones and then swapped in, so a crash while saving leaves the last good one.

mod claim;
mod installer;
mod keeper;
mod settings;

pub use claim::Claim;
pub use keeper::Keeper;
pub use settings::{Look, Scheme, Settings, Updates};

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io};

const SETTINGS: &str = "settings.json";
const GAMES: &str = "games";

/// The folder with a person's games and choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    folder: PathBuf,
    /// Where the program is, when it may have been installed.
    program: Option<PathBuf>,
}

/// Number of a saved game on this computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GameId(pub u32);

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
        Self { folder: folder.to_owned(), program: None }
    }

    /// Where everything is kept.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The choices made. One that cannot be understood counts as never made and leaves the others
    /// alone; a file that makes no sense at all is put aside as `settings.bad.json`.
    #[must_use]
    pub fn settings(&self) -> Settings {
        let path = self.folder.join(SETTINGS);
        let Ok(text) = fs::read_to_string(&path) else { return Settings::default() };
        Settings::salvage(&text).unwrap_or_else(|| {
            // Without room for the copy there is nothing more to save.
            let _ = fs::rename(&path, path.with_extension("bad.json"));
            Settings::default()
        })
    }

    /// Remembers the choices.
    ///
    /// # Errors
    /// When the disk refuses.
    pub fn remember(&self, settings: &Settings) -> io::Result<()> {
        replace(&self.folder.join(SETTINGS), &serde_json::to_string_pretty(settings)?)
    }

    /// Every saved game and when it was saved, the last one first.
    #[must_use]
    pub fn games(&self) -> Vec<(GameId, SystemTime)> {
        let Ok(files) = fs::read_dir(self.folder.join(GAMES)) else { return Vec::new() };
        let mut games: Vec<_> = files.flatten().filter_map(|file| found(&file)).collect();
        games.sort_unstable_by_key(|(id, saved)| std::cmp::Reverse((*saved, *id)));
        games
    }

    /// The text of a saved game.
    ///
    /// # Errors
    /// When it is gone or the disk refuses.
    pub fn game(&self, id: GameId) -> io::Result<String> {
        fs::read_to_string(self.file(id))
    }

    /// A number that no saved game has.
    #[must_use]
    pub fn fresh(&self) -> GameId {
        GameId(self.games().iter().map(|(id, _)| id.0).max().unwrap_or(0).saturating_add(1))
    }

    /// Saves the text of a game, over what it had before.
    ///
    /// # Errors
    /// When the disk refuses. The old text then stays.
    pub fn keep(&self, id: GameId, text: &str) -> io::Result<()> {
        replace(&self.file(id), text)
    }

    /// Deletes a saved game.
    ///
    /// # Errors
    /// When the disk refuses. That it was gone already is no error.
    pub fn forget(&self, id: GameId) -> io::Result<()> {
        match fs::remove_file(self.file(id)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            done => done,
        }
    }

    fn file(&self, id: GameId) -> PathBuf {
        self.folder.join(GAMES).join(format!("game-{}.json", id.0))
    }
}

fn found(file: &fs::DirEntry) -> Option<(GameId, SystemTime)> {
    let name = file.file_name().into_string().ok()?;
    let id = name.strip_prefix("game-")?.strip_suffix(".json")?.parse().ok()?;
    Some((GameId(id), file.metadata().ok()?.modified().ok()?))
}

fn replace(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("new");
    let mut file = fs::File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(fresh, path)
}

/// The code of the system's language, such as `gl-ES`.
#[must_use]
pub fn system_language() -> String {
    sys_locale::get_locale().unwrap_or_default()
}
