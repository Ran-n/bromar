/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:02:06.436855
+ Revised: 	2026/12/28 01:02:06.436855
*/

//! Newer versions of the program: what the screen shows of the updater, and what it asks of it.

use bevy::prelude::*;
use bromar_updater::{AutomaticChecks, Progress, SourceFailure, State, Version};

/// Where the updater stands. How far a download is stays in [`Fetched`], since it changes often.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Upkeep {
    pub state: State,
    /// Why the check that the person asked for failed.
    pub failed: Option<Vec<SourceFailure>>,
    /// The version that runs for the first time after an update.
    pub arrived: Option<Version>,
    /// The version whose installer did not start when the program closed.
    pub missed: Option<String>,
}

impl Default for Upkeep {
    fn default() -> Self {
        Self { state: State::SourceBuild, failed: None, arrived: None, missed: None }
    }
}

/// How far the download is.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fetched(pub Option<Progress>);

/// What the screen asks of the updater.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum Renew {
    Check,
    /// Downloads the offered version, puts it in place and starts it.
    Install,
    Cancel,
    Skip(Version),
    StopSkipping,
    /// Puts away what the notice says.
    Dismiss,
    /// Looks for new versions by itself, or not.
    Automatic(AutomaticChecks),
    /// Closes the program and starts the version that is ready.
    Restart,
}

pub fn build(app: &mut App) {
    app.init_resource::<Upkeep>();
    app.init_resource::<Fetched>();
    app.add_message::<Renew>();
}
