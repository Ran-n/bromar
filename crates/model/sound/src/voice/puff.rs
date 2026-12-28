/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.943894
+ Revised: 	2026/12/28 01:05:45.876934
*/

//! A puff of noise: a footstep, a scratch, the dust of a blow.

use crate::RATE;
use crate::chance::Chance;
use crate::filter::Band;
use crate::voice::Voice;
use crate::wave::{fall, frames};

/// One puff.
#[derive(Clone, Copy)]
pub struct Puff {
    /// Where most of it lies, in hertz.
    pub hertz: f32,
    /// How wide it is: 0.2 whistles, 2 rushes.
    pub width: f32,
    /// Seconds that it takes to come.
    pub come: f32,
    /// Seconds that it takes to die away.
    pub ring: f32,
}

impl Voice for Puff {
    fn play(&self, chance: &mut Chance) -> Vec<f32> {
        // Two filters in a row leave little hiss above the puff.
        let mut first = Band::new(self.hertz, self.width);
        let mut second = Band::new(self.hertz, self.width);
        let come = (self.come * RATE as f32).max(1.0);
        let fall = fall(self.ring);
        let mut level = 1.0;
        let step = |frame: usize| {
            let start = frame as f32 / come;
            if start >= 1.0 {
                level *= fall;
            }
            4.0 * start.min(1.0) * level * second.pass(first.pass(chance.noise()))
        };
        (0..frames(self.come + self.ring)).map(step).collect()
    }
}
