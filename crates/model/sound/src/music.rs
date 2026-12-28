/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.458290
+ Revised: 	2026/12/28 01:05:45.589882
*/

//! The music: one theme, played in peace and in war, and quiet music for planning.
//!
//! `theme` holds what is sung, `stage` how the players play it, and each tune its own form.

mod calm;
mod menu;
pub mod stage;
pub mod theme;
mod war;

use crate::Tune;
use crate::clip::Clip;

/// Plays a tune from beginning to end. The end leads into the beginning.
#[must_use]
pub fn tune(tune: Tune) -> Clip {
    match tune {
        Tune::Menu => menu::play(),
        Tune::Calm => calm::play(),
        Tune::War => war::play(),
    }
}
