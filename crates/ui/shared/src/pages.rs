/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:59.964034
+ Revised: 	2026/12/28 12:11:18.885463
*/

//! Pages that open over the map.

use crate::Stage;
use bevy::prelude::*;

/// What is open. The game waits while anything but [`Page::Table`] is.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Page {
    /// Nothing: the first screen before a game, and the map during one.
    #[default]
    Table,
    /// Choosing a home and the rivals.
    NewGame,
    /// The saved games.
    Games,
    Help,
    Settings,
    About,
    /// The menu during a game.
    Pause,
    /// Asking for a licence key.
    Licence,
}

impl Page {
    /// Where one goes back to.
    #[must_use]
    pub const fn back(self, stage: Stage) -> Self {
        match (self, stage) {
            (Self::About, _) => Self::Settings,
            (_, Stage::Start) | (Self::Table | Self::Pause, _) => Self::Table,
            _ => Self::Pause,
        }
    }
}

pub fn build(app: &mut App) {
    app.init_resource::<Page>();
    app.add_systems(OnEnter(Stage::Start), |mut page: ResMut<Page>| {
        page.set_if_neq(Page::Table);
    });
}
