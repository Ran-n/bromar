/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.194656
+ Revised: 	2026/12/28 01:05:46.015974
*/

//! Pitches and the waves that the voices are made of.

use crate::RATE;
use std::f32::consts::TAU;

/// Frames in so many seconds.
pub fn frames(seconds: f32) -> usize {
    (seconds * RATE as f32) as usize
}

/// The frequency of a pitch, where 69 is the A of 440 Hz and 1 is a semitone.
pub fn hertz(pitch: f32) -> f32 {
    440.0 * ((pitch - 69.0) / 12.0).exp2()
}

/// What a level is multiplied by in each frame to fall by 60 dB in `seconds`.
pub fn fall(seconds: f32) -> f32 {
    0.001_f32.powf(1.0 / (seconds * RATE as f32))
}

/// How far into its turn a wave is, from 0 up to 1.
pub struct Phase(pub f32);

impl Phase {
    /// The place now, moving on by one frame. `hertz` stays below [`RATE`].
    pub fn step(&mut self, hertz: f32) -> f32 {
        let now = self.0;
        self.0 += hertz / RATE as f32;
        if self.0 >= 1.0 {
            self.0 -= 1.0;
        }
        now
    }
}

/// The sine at a place from 0 up to 1. Without branches, so that whole blocks are worked out at
/// once, several times faster than with the standard one.
pub fn sine(turn: f32) -> f32 {
    let back = 0.5 - turn;
    let near = 0.25 - (back.abs() - 0.25).abs();
    quarter(near).copysign(back)
}

/// The cosine at a place from 0 up to 1.
pub fn cosine(turn: f32) -> f32 {
    quarter((turn - 0.5).abs() - 0.25)
}

/// The sine within a quarter of a turn to each side of 0.
fn quarter(turn: f32) -> f32 {
    let a = turn * TAU;
    let b = a * a;
    a * (1.0 + b * (-1.0 / 6.0 + b * (1.0 / 120.0 + b * (-1.0 / 5040.0 + b / 362_880.0))))
}

/// A wave with every harmonic, each `edge` times as strong as the one before it. `edge` goes from
/// 0, a sine, up to but not including 1, and the loudness stays the same.
pub struct Rich {
    level: f32,
    twice: f32,
    whole: f32,
}

impl Rich {
    pub fn new(edge: f32) -> Self {
        let square = edge * edge;
        Self { level: (1.0 - square).sqrt(), twice: 2.0 * edge, whole: 1.0 + square }
    }

    /// The wave at a place from 0 up to 1.
    pub fn at(&self, turn: f32) -> f32 {
        sine(turn) * self.level / (self.whole - self.twice * cosine(turn))
    }
}
