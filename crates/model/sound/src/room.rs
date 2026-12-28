/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.523612
+ Revised: 	2026/12/28 01:05:45.638508
*/

//! The room that everything sounds in: a stereo reverb.

use crate::filter::Low;
use crate::wave::fall;

/// Frames of each line. They share no divisor, so that echoes never pile up.
const LINES: [usize; 8] = [1123, 1303, 1559, 1787, 2011, 2269, 2557, 2879];
/// Frames of the steps that blur a sound before it reaches the lines.
const BLURS: [usize; 3] = [149, 353, 571];
/// Above this the walls take more away, in hertz.
const SOFT_WALLS: f32 = 4_800.0;
/// Low sounds stay out of the room, or it turns to mud, in hertz.
const MUD: f32 = 170.0;

/// A line that gives back what went in some frames before.
struct Line {
    kept: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(frames: usize) -> Self {
        Self { kept: vec![0.0; frames], at: 0 }
    }

    fn oldest(&self) -> f32 {
        self.kept[self.at]
    }

    fn push(&mut self, sample: f32) {
        self.kept[self.at] = sample;
        self.at += 1;
        if self.at == self.kept.len() {
            self.at = 0;
        }
    }

    /// Spreads a sound in time without changing its colour.
    fn blur(&mut self, sample: f32) -> f32 {
        let old = self.oldest();
        let new = sample + 0.6 * old;
        self.push(new);
        old - 0.6 * new
    }
}

struct Wall {
    line: Line,
    soft: Low,
    keep: f32,
}

/// A room, with what still echoes in it.
pub struct Room {
    mud: Low,
    blurs: [Line; 3],
    walls: [Wall; 8],
}

impl Room {
    /// A room where a sound dies away in `seconds`.
    pub fn new(seconds: f32) -> Self {
        let wall = |frames: usize| Wall {
            line: Line::new(frames),
            soft: Low::new(SOFT_WALLS),
            keep: fall(seconds).powi(frames as i32),
        };
        Self { mud: Low::new(MUD), blurs: BLURS.map(Line::new), walls: LINES.map(wall) }
    }

    /// Puts one sample in and gives what is heard on the left and on the right.
    pub fn pass(&mut self, sample: f32) -> [f32; 2] {
        let clean = sample - self.mud.pass(sample);
        let blurred = self.blurs.iter_mut().fold(clean, |sound, line| line.blur(sound));
        let mut heard = [0.0; 8];
        for (out, wall) in heard.iter_mut().zip(&mut self.walls) {
            *out = wall.soft.pass(wall.line.oldest()) * wall.keep;
        }
        let shared = heard.iter().sum::<f32>() * 0.25;
        for (out, wall) in heard.iter().zip(&mut self.walls) {
            wall.line.push(blurred + out - shared);
        }
        let [a, b, c, d, e, f, g, h] = heard;
        [(a - c + e - g) * 0.5, (b - d + f - h) * 0.5]
    }
}
