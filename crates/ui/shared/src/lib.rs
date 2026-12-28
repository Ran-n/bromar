/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.973334
+ Revised: 	2026/12/28 14:04:49.095844
*/

//! What the map and the panels share: the game on the table, colours, letters and buttons.

pub mod button;
pub mod canvas;
pub mod desk;
pub mod flags;
pub mod icons;
pub mod languages;
pub mod licence;
pub mod pages;
pub mod prefs;
pub mod realm;
pub mod shelf;
pub mod theme;
pub mod upkeep;

pub use desk::{Choice, Desk, Stage, WorldMap};
pub use licence::{Lock, Permit};
pub use pages::Page;
pub use prefs::Prefs;

use bevy::prelude::*;
use bromar_language::{Language, Text as Words, player, region};
use bromar_rules::{PactKind, PlayerId};
use bromar_world::RegionId;
use std::fmt::Display;

/// The language in use.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speech(pub Language);

impl Speech {
    #[must_use]
    pub fn say(self, text: Words) -> &'static str {
        self.0.say(text)
    }

    /// A text with values in its open places.
    #[must_use]
    pub fn say_with(self, text: Words, values: &[&dyn Display]) -> String {
        self.0.say_with(text, values)
    }

    #[must_use]
    pub fn region(self, id: RegionId) -> &'static str {
        region(self.0, id.region().key)
    }

    #[must_use]
    pub fn player(self, id: PlayerId) -> &'static str {
        player(self.0, id.0)
    }

    /// The name of a kind of treaty.
    #[must_use]
    pub fn pact(self, kind: PactKind) -> String {
        match kind {
            PactKind::Peace => self.say(Words::Peace).to_owned(),
            PactKind::Alliance => self.say(Words::Alliance).to_owned(),
            PactKind::Trade => self.say(Words::Trade).to_owned(),
            PactKind::Passage => self.say(Words::Passage).to_owned(),
            PactKind::Tribute(gold) => self.say_with(Words::TributeOf, &[&gold]),
        }
    }
}

/// Writing on the colour of a player that can be read.
#[must_use]
pub fn ink_on(colour: Color) -> Color {
    if colour.luminance() > 0.3 { Color::srgb(0.17, 0.11, 0.09) } else { Color::WHITE }
}

/// The colour of a player: on the map, on flags and beside names.
#[must_use]
pub fn colour_of(player: Option<PlayerId>) -> Color {
    let web = match player.map(|player| player.0) {
        None => 0x00D8_C9A3,
        Some(0) => 0x00C4_543E,
        Some(1) => 0x003A_7A8C,
        Some(2) => 0x00D6_A442,
        Some(3) => 0x007A_5C8C,
        Some(4) => 0x005F_8F4E,
        Some(_) => 0x0060_5A58,
    };
    flags::web(web)
}

/// Everything in this crate. It needs a [`Speech`].
pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        theme::build(app);
        button::build(app);
        flags::build(app);
        icons::build(app);
        languages::build(app);
        desk::build(app);
        licence::build(app);
        pages::build(app);
        prefs::build(app);
        shelf::build(app);
        upkeep::build(app);
    }
}
