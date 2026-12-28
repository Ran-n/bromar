/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.860621
+ Revised: 	2026/12/28 01:05:45.841961
*/

//! A plucked string: harp, lyre or a low string of gut (Karplus-Strong).

use crate::RATE;
use crate::chance::Chance;
use crate::filter::Low;
use crate::voice::Voice;
use crate::wave::{fall, frames, hertz};

/// Where along the string it is plucked.
const PLUCKED_AT: f32 = 0.22;
/// Seconds that the finger takes to leave the string.
const FINGER: f32 = 0.002;
/// The share of its ring that is kept: what comes after it is too soft to hear.
const HEARD: f32 = 0.65;
/// Seconds of the fade that ends a note that still sounds a little.
const LAST: f32 = 0.15;

/// One note of a plucked string.
pub struct Pluck {
    pub pitch: f32,
    /// From 0, a soft fingertip, to 1, a hard nail.
    pub force: f32,
    /// Seconds until it has died away, at least half a second.
    pub ring: f32,
}

impl Pluck {
    /// The shape of the string when it is let go: a corner where the finger was, a little rough.
    /// The bridge feels both the shape and its slope, and the slope is what makes it bright.
    fn pull(&self, whole: usize, chance: &mut Chance) -> Vec<f32> {
        let corner = whole as f32 * PLUCKED_AT;
        let rest = whole as f32 - corner;
        let shape = |frame: usize| {
            let at = frame as f32;
            let (string, slope) =
                if at < corner { (at / corner, 1.0) } else { ((whole as f32 - at) / rest, 0.0) };
            1.7 * string + 0.9 * slope + 0.25 * self.force * chance.noise()
        };
        let mut string: Vec<f32> = (0..whole).map(shape).collect();
        // The second time round it is as smooth where the string closes as anywhere else.
        let mut finger = Low::new(2_200.0 + 6_500.0 * self.force);
        for _ in 0..2 {
            string.iter_mut().for_each(|sample| *sample = finger.pass(*sample));
        }
        let middle = string.iter().sum::<f32>() / whole as f32;
        string.iter_mut().for_each(|sample| *sample -= middle);
        string
    }
}

/// Lets the sound come and go without a click.
fn soften(sound: &mut [f32]) {
    let (start, end) = (frames(FINGER), frames(LAST));
    let from = sound.len() - end;
    for (frame, sample) in sound[..start].iter_mut().enumerate() {
        *sample *= frame as f32 / start as f32;
    }
    for (frame, sample) in sound[from..].iter_mut().enumerate() {
        *sample *= 1.0 - frame as f32 / end as f32;
    }
}

impl Voice for Pluck {
    fn play(&self, chance: &mut Chance) -> Vec<f32> {
        let period = RATE as f32 / hertz(self.pitch);
        let blunt = 0.5 - 0.3 * self.force;
        // The filter and the all-pass take up the part of the period that is not a whole frame.
        let whole = (period - blunt - 0.1) as usize;
        let part = period - blunt - whole as f32;
        let bend = (1.0 - part) / (1.0 + part);
        let keep = fall(self.ring).powf(period);
        let mut string = self.pull(whole, chance);
        let end = string[whole - 1];
        let (mut at, mut last, mut into, mut out) = (0, end, end, end);
        let step = |_| {
            let now = string[at];
            let soft = keep * (now + blunt * (last - now));
            last = now;
            out = bend * (soft - out) + into;
            into = soft;
            string[at] = out;
            at = if at + 1 == whole { 0 } else { at + 1 };
            now
        };
        let mut sound: Vec<f32> = (0..frames(self.ring * HEARD)).map(step).collect();
        soften(&mut sound);
        sound
    }
}
