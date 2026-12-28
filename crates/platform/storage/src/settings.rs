/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:41.768845
+ Revised: 	2026/12/28 15:32:42.008726
*/

//! What a person chose, remembered between games.

use bromar_rivals::Setup;
use bromar_steward::Plan;
use serde::{Deserialize, Serialize};

/// How the world is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Look {
    #[default]
    Painted,
    OldAtlas,
    WarRoom,
}

impl Look {
    pub const ALL: [Self; 3] = [Self::Painted, Self::OldAtlas, Self::WarRoom];
}

/// Whether the screen is light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    /// As the system is.
    #[default]
    System,
    Light,
    Dark,
}

impl Scheme {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}

/// Everything that can be chosen. A file from another version may lack some of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The code of the language, once one was chosen.
    pub language: Option<String>,
    /// The installer's note whose language was taken last.
    pub installer: Option<String>,
    pub look: Look,
    pub scheme: Scheme,
    /// Whether the game runs in a window instead of filling the screen.
    pub windowed: bool,
    /// How loud music and effects are, from 0 to [`Settings::LOUDEST`].
    pub music: u8,
    pub effects: u8,
    /// Whether armies march fast.
    pub hurry: bool,
    /// Whether the map shows the food and gold that each region gives.
    pub harvest: bool,
    /// What was chosen for the last game.
    pub setup: Option<Setup>,
    /// How the realm was run in the last game.
    pub plan: Option<Plan>,
    pub updates: Updates,
}

/// What the updater remembers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// Whether it looks for updates by itself.
    pub automatic: bool,
    /// When it last got an answer, in seconds since 1970.
    pub last_check: Option<u64>,
    /// The version that is not to be offered.
    pub skipped: Option<String>,
    /// The version that ran last, to notice the first run after an update.
    pub last_run: Option<String>,
    /// The version that could not be started when the program closed, to be told once.
    pub missed: Option<String>,
}

impl Settings {
    pub const LOUDEST: u8 = 10;

    /// Reads each choice by itself. `None` when the text is no list of choices.
    pub(crate) fn salvage(text: &str) -> Option<Self> {
        let read: serde_json::Map<_, _> = serde_json::from_str(text).ok()?;
        let mut kept = serde_json::to_value(Self::default()).ok()?;
        for (name, choice) in read {
            let mut tried = kept.clone();
            tried[name] = choice;
            if serde_json::from_value::<Self>(tried.clone()).is_ok() {
                kept = tried;
            }
        }
        serde_json::from_value(kept).ok()
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            installer: None,
            look: Look::default(),
            scheme: Scheme::default(),
            windowed: false,
            music: 5,
            effects: 7,
            hurry: false,
            harvest: true,
            setup: None,
            plan: None,
            updates: Updates::default(),
        }
    }
}

impl Default for Updates {
    fn default() -> Self {
        Self { automatic: true, last_check: None, skipped: None, last_run: None, missed: None }
    }
}
