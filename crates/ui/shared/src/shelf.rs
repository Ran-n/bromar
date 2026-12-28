/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:02:05.054599
+ Revised: 	2026/12/28 01:02:05.054599
*/

//! The saved games as the screen shows them, and what it asks of whoever keeps them.

use bevy::prelude::*;
use bromar_save::{Summary, Unreadable};
use bromar_storage::GameId;
use std::time::SystemTime;

/// A saved game in the list.
#[derive(Clone, Debug)]
pub struct Kept {
    pub id: GameId,
    pub saved: SystemTime,
    pub summary: Result<Summary, Unreadable>,
}

/// Every saved game, the last one first.
#[derive(Resource, Clone, Debug, Default)]
pub struct Shelf(pub Vec<Kept>);

impl Shelf {
    /// The game to go on with: the last one that is not over.
    #[must_use]
    pub fn unfinished(&self) -> Option<&Kept> {
        self.0.iter().find(|kept| kept.summary.as_ref().is_ok_and(|summary| !summary.over))
    }
}

/// What the screen asks for.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Open(GameId),
    Forget(GameId),
    /// Puts the game away and goes to the first screen.
    Leave,
    Quit,
}

/// Something that went wrong with a file, for the person to know.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trouble {
    #[default]
    None,
    /// The game or a choice could not be written.
    NotSaved,
    /// A game could not be read.
    NotRead,
    /// A newer version of the program made the game.
    TooNew,
}

pub fn build(app: &mut App) {
    app.init_resource::<Shelf>();
    app.init_resource::<Trouble>();
    app.add_message::<Ask>();
}
