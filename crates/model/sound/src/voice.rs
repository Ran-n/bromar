/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.114146
+ Revised: 	2026/12/28 01:05:45.962496
*/

//! The instruments. Each one plays a single note into a list of samples, at a loudness near 1.
//!
//! Where a note is heard, and how loud, is for [`crate::mix`]; which notes, for [`crate::music`]
//! and [`crate::effects`].

use crate::chance::Chance;

mod drum;
mod metal;
mod pipe;
mod pluck;
mod puff;
mod tone;

pub use drum::Drum;
pub use metal::{Metal, Partial};
pub use pipe::Pipe;
pub use pluck::Pluck;
pub use puff::Puff;
pub use tone::Tone;

/// Something that can play one note.
pub trait Voice {
    /// The note, starting and ending in silence. `chance` keeps two notes from being alike.
    fn play(&self, chance: &mut Chance) -> Vec<f32>;
}
