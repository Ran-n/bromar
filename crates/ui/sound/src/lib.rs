/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:02:10.186891
+ Revised: 	2026/12/28 01:02:10.186891
*/

//! Music and effects for what happens in the game.
//!
//! `listen` turns what changed into [`Heard`] messages, and `play` makes them heard. The sounds
//! themselves are composed in `bromar-sound`. A silent program still says what would be heard, so
//! that tests can check it without a sound.

mod listen;
mod play;

pub use listen::Heard;

use bevy::prelude::*;

/// Whether anything reaches the loudspeakers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Loud,
    /// For tests, and for whoever starts the program with `--silent`.
    Silent,
}

pub struct SoundPlugin(pub Voice);

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        listen::build(app);
        if self.0 == Voice::Loud {
            play::build(app);
        }
    }
}
