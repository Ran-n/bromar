/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.786500
+ Revised: 	2026/12/28 01:05:45.805192
*/

//! A wooden flute with breath in it.

use crate::RATE;
use crate::chance::Chance;
use crate::filter::Band;
use crate::voice::Voice;
use crate::wave::{Phase, cosine, frames, hertz, sine};

/// Seconds that a note takes to speak and to stop.
const SPEAK: f32 = 0.045;
const STOP: f32 = 0.09;
/// Seconds before the player lets a long note tremble, and how long that takes to grow.
const STRAIGHT: f32 = 0.3;
const GROW: f32 = 0.5;

/// One note of a flute.
pub struct Pipe {
    pub pitch: f32,
    pub seconds: f32,
    /// How hard it is blown, from 0 to 1.
    pub force: f32,
}

impl Pipe {
    /// The first four harmonics, the higher ones stronger when it is blown hard.
    fn wood(&self, turn: f32) -> f32 {
        let (one, side) = (sine(turn), cosine(turn));
        let two = 2.0 * one * side;
        let three = one * (3.0 - 4.0 * one * one);
        let four = 2.0 * two * (1.0 - 2.0 * one * one);
        one + (0.12 + 0.22 * self.force) * two + 0.24 * self.force * three + 0.07 * four
    }
}

impl Voice for Pipe {
    fn play(&self, chance: &mut Chance) -> Vec<f32> {
        let length = frames(self.seconds);
        let base = hertz(self.pitch);
        let mut air = Band::new(base * 2.0, 0.9);
        let (mut wave, mut shake) = (Phase(0.0), Phase(0.0));
        let pace = chance.near(5.1, 0.4);
        let step = |frame: usize| {
            let at = frame as f32 / RATE as f32;
            let left = (length - frame) as f32 / RATE as f32;
            let level = (at / SPEAK).min(left / STOP).min(1.0);
            let grown = ((at - STRAIGHT) / GROW).clamp(0.0, 1.0);
            let tremble = sine(shake.step(pace)) * grown;
            // A note starts a little flat, until the air column has settled.
            let flat = (1.0 - at / 0.06).max(0.0) * 0.02;
            let turn = wave.step(base * (1.0 + 0.008 * tremble - flat));
            let chiff = 1.0 + 3.0 * (1.0 - at / 0.05).max(0.0);
            let breath = air.pass(chance.noise()) * 0.16 * chiff;
            let swell = 1.0 + 0.12 * tremble;
            level * level * (self.wood(turn) * swell + breath)
        };
        (0..length).map(step).collect()
    }
}
