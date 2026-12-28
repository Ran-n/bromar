/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:56.752216
+ Revised: 	2026/12/28 01:05:45.288567
*/

//! The short sounds, by where they belong: the desk, the field, treaties and the end of a game.
//!
//! Each one is given a loudness of its own, so that what repeats a lot stays in the background.

mod desk;
mod ending;
mod field;
mod treaty;

use crate::Effect;
use crate::clip::Clip;
use crate::mix::Mix;
use crate::scene::Scene;
use crate::voice::Partial;

/// Makes the sound of something that happens.
#[must_use]
pub fn effect(effect: Effect) -> Clip {
    match effect {
        Effect::Press => desk::press(),
        Effect::Choose => desk::choose(),
        Effect::Order => desk::order(),
        Effect::Recruit => desk::recruit(),
        Effect::Build => desk::build(),
        Effect::March => field::march(),
        Effect::Clash => field::clash(),
        Effect::Taken => field::taken(),
        Effect::Lost => field::lost(),
        Effect::Betrayal => treaty::betrayal(),
        Effect::Signed => treaty::signed(),
        Effect::Refused => treaty::refused(),
        Effect::Offer => treaty::offer(),
        Effect::Victory => ending::victory(),
        Effect::Defeat => ending::defeat(),
    }
}

/// An empty scene for an effect of so many seconds.
fn scene(seconds: f32, seed: u32) -> Scene {
    Scene::new(Mix::once(seconds), seed)
}

/// Shorthand for the tables of what a struck thing gives.
const fn partial(ratio: f32, gain: f32, ring: f32) -> Partial {
    Partial { ratio, gain, ring }
}

/// A block of hard wood.
const WOOD: &[Partial] =
    &[partial(1.0, 1.0, 0.07), partial(2.57, 0.45, 0.04), partial(4.9, 0.12, 0.02)];
