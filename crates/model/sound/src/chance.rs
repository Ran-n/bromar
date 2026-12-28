/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:55.720844
+ Revised: 	2026/12/28 01:05:45.106107
*/

//! Numbers that look random and are the same every time.

/// A small generator (xorshift) that starts from a fixed seed.
pub struct Chance {
    state: u32,
}

impl Chance {
    pub fn new(seed: u32) -> Self {
        Self { state: seed.wrapping_mul(0x9E37_79B9) | 1 }
    }

    /// Between -1 and 1.
    pub fn noise(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.state as i32 as f32 / 2_147_483_648.0
    }

    /// Between 0 and 1.
    pub fn share(&mut self) -> f32 {
        self.noise().abs()
    }

    /// Around `middle`, at most `spread` away and mostly nearer.
    pub fn near(&mut self, middle: f32, spread: f32) -> f32 {
        middle + spread * 0.5 * (self.noise() + self.noise())
    }
}
