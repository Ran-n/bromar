/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.030298
+ Revised: 	2026/12/28 01:05:45.916799
*/

//! A held tone rich in harmonics: horn, drone, pad and low strings.

use crate::RATE;
use crate::chance::Chance;
use crate::voice::Voice;
use crate::wave::{Phase, Rich, frames, hertz, sine};

/// Seconds before a player begins to let a note tremble.
const STRAIGHT: f32 = 0.35;
/// Frames that the pitch and the colour stay the same, to save work.
const HELD: usize = 32;
/// How much higher a semitone is, as a share.
const SEMITONE: f32 = 0.0595;

/// One held note.
#[derive(Clone, Copy)]
pub struct Tone {
    pub pitch: f32,
    pub seconds: f32,
    /// Seconds that it takes to come and to go, within `seconds`.
    pub ends: [f32; 2],
    /// How rich it is when soft and when loud, each from 0 up to but not including 1.
    pub edge: [f32; 2],
    /// Semitones that it has moved by when it ends.
    pub bend: f32,
    /// Semitones that it trembles by.
    pub tremble: f32,
}

impl Tone {
    /// A horn, brighter as it swells. `force` goes from 0 to 1.
    pub fn horn(pitch: f32, seconds: f32, force: f32) -> Self {
        let edge = [0.15, 0.42 + 0.3 * force];
        Self { pitch, seconds, ends: [0.05, 0.16], edge, bend: 0.0, tremble: 0.09 }
    }

    /// One reed of a drone.
    pub fn drone(pitch: f32, seconds: f32) -> Self {
        Self { pitch, seconds, ends: [1.6, 1.6], edge: [0.3, 0.66], bend: 0.0, tremble: 0.0 }
    }

    /// A soft bed of voices.
    pub fn pad(pitch: f32, seconds: f32) -> Self {
        Self { pitch, seconds, ends: [0.9, 1.1], edge: [0.1, 0.42], bend: 0.0, tremble: 0.05 }
    }
}

/// Eases a straight line from 0 to 1.
fn smooth(level: f32) -> f32 {
    level * level * (3.0 - 2.0 * level)
}

impl Voice for Tone {
    fn play(&self, _: &mut Chance) -> Vec<f32> {
        let length = frames(self.seconds);
        let base = hertz(self.pitch);
        let slide = self.bend / length as f32;
        // Each pitch trembles at its own pace, as different players do.
        let pace = 4.6 + (self.pitch * 0.37).fract();
        let mut shake = Phase(0.0);
        let mut turn = 0.0_f32;
        let mut sound = Vec::with_capacity(length + HELD);
        for from in (0..length).step_by(HELD) {
            let from = from as f32;
            let settled = (from / RATE as f32 / STRAIGHT - 1.0).clamp(0.0, 1.0);
            let tremble = sine(shake.step(pace * HELD as f32)) * self.tremble * settled;
            let step = base * (1.0 + SEMITONE * (tremble + slide * from)) / RATE as f32;
            sound.extend(self.block(from, length as f32, [turn, step]));
            turn = (turn + step * HELD as f32).fract();
        }
        sound.truncate(length);
        sound
    }
}

impl Tone {
    /// The frames from one on, for a wave that is at `turn` and moves on by `step` a frame.
    fn block(&self, from: f32, length: f32, [turn, step]: [f32; 2]) -> [f32; HELD] {
        let [come, go] = self.ends.map(|seconds| 1.0 / (seconds * RATE as f32));
        let level = |at: f32| smooth((at * come).min((length - at) * go).min(1.0));
        let [soft, loud] = self.edge;
        let rich = Rich::new(soft + (loud - soft) * level(from));
        let mut block = [0.0; HELD];
        for (ahead, sample) in block.iter_mut().enumerate() {
            let ahead = ahead as u16 as f32;
            let now = turn + ahead * step;
            *sample = level(from + ahead) * rich.at(now - now as i32 as f32);
        }
        block
    }
}
