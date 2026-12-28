/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.589047
+ Revised: 	2026/12/28 01:05:45.682182
*/

//! The players on their table: adds voices to a mix, each a little different from the last.

use crate::chance::Chance;
use crate::clip::Clip;
use crate::mix::{Finish, Mix, Spot};
use crate::voice::Voice;

/// A mix with the chance that its players share.
pub struct Scene {
    pub chance: Chance,
    mix: Mix,
}

impl Scene {
    pub fn new(mix: Mix, seed: u32) -> Self {
        Self { chance: Chance::new(seed), mix }
    }

    /// Plays one voice.
    pub fn add(&mut self, voice: &impl Voice, spot: Spot) {
        self.mix.add(&voice.play(&mut self.chance), spot);
    }

    /// Ends the scene in a room of so many seconds, as loud as told.
    pub fn finish(self, room: f32, loud: f32) -> Clip {
        self.mix.finish(&Finish { room, loud })
    }
}
