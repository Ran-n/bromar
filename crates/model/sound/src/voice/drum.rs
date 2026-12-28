/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.651498
+ Revised: 	2026/12/28 01:05:45.726777
*/

//! Drums with a skin: a frame drum played by hand and a large war drum.

use crate::RATE;
use crate::chance::Chance;
use crate::filter::Band;
use crate::voice::Voice;
use crate::wave::{Phase, fall, frames, sine};

/// A kind of drum, or a way of striking it.
#[derive(Clone, Copy)]
pub struct Drum {
    /// Where its skin comes to rest, in hertz.
    pub hertz: f32,
    /// Seconds that it rings.
    pub ring: f32,
    /// How much of the hand or the stick is heard.
    pub slap: f32,
    /// Where the slap lies, in hertz.
    pub skin: f32,
}

impl Drum {
    /// A frame drum struck near the middle.
    pub const FRAME: Self = Self { hertz: 82.0, ring: 0.75, slap: 0.5, skin: 900.0 };
    /// A frame drum struck at the rim with the fingers.
    pub const RIM: Self = Self { hertz: 235.0, ring: 0.2, slap: 0.9, skin: 2_300.0 };
    /// A war drum struck with a heavy stick.
    pub const WAR: Self = Self { hertz: 58.0, ring: 1.3, slap: 0.55, skin: 420.0 };
}

impl Voice for Drum {
    fn play(&self, chance: &mut Chance) -> Vec<f32> {
        let mut skin = Band::new(self.skin, 1.4);
        let (mut deep, mut high) = (Phase(0.0), Phase(0.0));
        let falls = [self.ring, self.ring * 0.45, 0.09, 0.12].map(fall);
        let mut levels = [1.0_f32; 4];
        let length = frames(self.ring);
        let step = |frame: usize| {
            for (level, fall) in levels.iter_mut().zip(falls) {
                *level *= fall;
            }
            let [low, second, slap, tight] = levels;
            // A blow stretches the skin, so it starts higher.
            let now = self.hertz * (1.0 + 0.7 * tight);
            let body = sine(deep.step(now)) * low + 0.4 * sine(high.step(now * 1.59)) * second;
            let start = (frame as f32 / 40.0).min(1.0);
            let end = ((length - frame) as f32 / (0.02 * RATE as f32)).min(1.0);
            start * end * (body + 2.0 * self.slap * slap * skin.pass(chance.noise()))
        };
        (0..length).map(step).collect()
    }
}
