/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:55.860851
+ Revised: 	2026/12/28 01:05:45.170402
*/

//! What the player does at the desk: buttons, regions, orders, recruits and castles.

use super::{WOOD, partial, scene};
use crate::clip::Clip;
use crate::mix::Spot;
use crate::voice::{Drum, Metal, Partial, Pluck, Puff};

const COIN: &[Partial] = &[
    partial(1.0, 1.0, 0.4),
    partial(1.51, 0.6, 0.3),
    partial(2.43, 0.25, 0.16),
    partial(0.42, 0.2, 0.08),
];
const STONE: &[Partial] = &[
    partial(1.0, 1.0, 0.16),
    partial(1.73, 0.7, 0.11),
    partial(2.91, 0.45, 0.08),
    partial(4.37, 0.2, 0.05),
];

/// A soft tick of wood.
pub fn press() -> Clip {
    let mut scene = scene(0.1, 1);
    scene.add(&Metal { hertz: 640.0, partials: WOOD }, Spot::new(0.0, 1.0).wet(0.0));
    scene.finish(0.3, 0.06)
}

/// A string and a touch of wood: a finger set down on the map.
pub fn choose() -> Clip {
    let mut scene = scene(0.45, 2);
    scene.add(&Metal { hertz: 420.0, partials: WOOD }, Spot::new(0.0, 0.4));
    scene.add(&Pluck { pitch: 69.0, force: 0.3, ring: 0.5 }, Spot::new(0.005, 0.8));
    scene.finish(0.5, 0.085)
}

/// Two taps and a low rising fifth: off you go.
pub fn order() -> Clip {
    let mut scene = scene(0.7, 3);
    for (at, pitch, gain) in [(0.0, 50.0, 0.7), (0.14, 57.0, 1.0)] {
        scene.add(&Drum::RIM, Spot::new(at, 0.45 * gain).pan(0.15));
        scene.add(&Drum::FRAME, Spot::new(at, 0.6 * gain));
        scene.add(&Pluck { pitch, force: 0.6, ring: 0.8 }, Spot::new(at, 0.9 * gain).pan(-0.15));
    }
    scene.finish(0.7, 0.14)
}

/// Two coins and a drum that calls.
pub fn recruit() -> Clip {
    let mut scene = scene(0.75, 4);
    for (at, hertz, pan) in [(0.0, 2_050.0, -0.2), (0.085, 2_440.0, 0.2)] {
        scene.add(&Metal { hertz, partials: COIN }, Spot::new(at, 0.3).pan(pan));
    }
    scene.add(&Drum::FRAME, Spot::new(0.2, 0.9));
    scene.add(&Drum::RIM, Spot::new(0.33, 0.4));
    scene.finish(0.6, 0.13)
}

/// A hammer on stone, twice.
pub fn build() -> Clip {
    let mut scene = scene(0.95, 5);
    let dust = Puff { hertz: 1_900.0, width: 1.2, come: 0.002, ring: 0.09 };
    for (at, hertz, gain) in [(0.0, 760.0, 1.0), (0.33, 715.0, 0.8)] {
        scene.add(&Metal { hertz, partials: STONE }, Spot::new(at, 0.7 * gain).pan(0.1));
        scene.add(&dust, Spot::new(at, 0.8 * gain).pan(-0.1));
        scene.add(&Drum::FRAME, Spot::new(at, 0.45 * gain));
    }
    scene.finish(0.8, 0.15)
}
