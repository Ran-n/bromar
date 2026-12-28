/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.721575
+ Revised: 	2026/12/28 01:05:45.767322
*/

//! Hard things that are struck: bells, coins, blades, stone and wood.

use crate::chance::Chance;
use crate::voice::Voice;
use crate::wave::{Phase, fall, frames, sine};

/// Frames that a blow takes to reach its full strength.
const BLOW: f32 = 30.0;

/// One of the pure tones that a struck thing gives at the same time.
#[derive(Clone, Copy)]
pub struct Partial {
    /// How many times the lowest frequency.
    pub ratio: f32,
    pub gain: f32,
    /// Seconds that it rings.
    pub ring: f32,
}

/// A struck thing.
pub struct Metal<'a> {
    pub hertz: f32,
    pub partials: &'a [Partial],
}

impl Metal<'_> {
    fn strike(&self, partial: &Partial, sound: &mut [f32]) {
        let mut wave = Phase(0.0);
        let fall = fall(partial.ring);
        let mut level = partial.gain;
        for (frame, sample) in sound.iter_mut().take(frames(partial.ring)).enumerate() {
            level *= fall;
            let start = (frame as f32 / BLOW).min(1.0);
            *sample += start * level * sine(wave.step(self.hertz * partial.ratio));
        }
    }
}

impl Voice for Metal<'_> {
    fn play(&self, _: &mut Chance) -> Vec<f32> {
        let longest = self.partials.iter().map(|partial| partial.ring).fold(0.0, f32::max);
        let mut sound = vec![0.0; frames(longest)];
        for partial in self.partials {
            self.strike(partial, &mut sound);
        }
        sound
    }
}
