/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:56.829012
+ Revised: 	2026/12/28 01:05:45.317266
*/

//! Filters that let a part of a sound through.

use crate::RATE;
use std::f32::consts::{PI, TAU};

/// Lets through what lies below a frequency, gently.
pub struct Low {
    share: f32,
    level: f32,
}

impl Low {
    pub fn new(hertz: f32) -> Self {
        Self { share: 1.0 - (-TAU * hertz / RATE as f32).exp(), level: 0.0 }
    }

    pub fn pass(&mut self, sample: f32) -> f32 {
        self.level += self.share * (sample - self.level);
        self.level
    }
}

/// Lets through what lies around a frequency.
pub struct Band {
    slope: f32,
    width: f32,
    scale: f32,
    first: f32,
    second: f32,
}

impl Band {
    /// `width` is about how much of the frequency goes through: 0.2 whistles, 2 rushes.
    pub fn new(hertz: f32, width: f32) -> Self {
        let slope = (PI * hertz / RATE as f32).tan();
        let scale = 1.0 / (1.0 + slope * (slope + width));
        Self { slope, width, scale, first: 0.0, second: 0.0 }
    }

    pub fn pass(&mut self, sample: f32) -> f32 {
        let band = self.scale * (self.first + self.slope * (sample - self.second));
        let low = self.second + self.slope * band;
        self.first = 2.0 * band - self.first;
        self.second = 2.0 * low - self.second;
        band * self.width
    }
}
