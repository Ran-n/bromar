/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:56.685292
+ Revised: 	2026/12/28 01:05:45.259313
*/

//! What happens between players: offers, treaties signed, refused and broken.

use super::{WOOD, partial, scene};
use crate::clip::Clip;
use crate::mix::Spot;
use crate::voice::{Drum, Metal, Partial, Pluck, Puff, Tone};

/// A small bell. The third above the strike note is minor, as in cast bells.
const BELL: &[Partial] = &[
    partial(0.5, 0.35, 1.5),
    partial(1.0, 1.0, 1.4),
    partial(1.19, 0.18, 0.8),
    partial(2.0, 0.4, 0.8),
    partial(2.99, 0.12, 0.4),
    partial(4.1, 0.05, 0.2),
];

/// A low cluster that grinds and swells, cut open by a drum.
pub fn betrayal() -> Clip {
    let mut scene = scene(2.3, 10);
    scene.add(&Drum::WAR, Spot::new(0.0, 1.0));
    let cluster = [(38.0, 0.45, 0.0), (45.0, 0.3, -0.3), (51.0, 0.3, 0.4), (56.0, 0.26, -0.5)];
    for (pitch, gain, pan) in cluster {
        let edge = [0.2, 0.72];
        let tone = Tone { ends: [0.05, 1.3], edge, bend: -0.5, ..Tone::horn(pitch, 1.9, 0.9) };
        scene.add(&tone, Spot::new(0.02, gain).pan(pan));
    }
    for (at, pitch) in [(0.0, 63.0), (0.07, 62.0), (0.14, 56.0)] {
        scene.add(&Pluck { pitch, force: 0.9, ring: 1.4 }, Spot::new(at, 0.5).pan(0.2));
    }
    scene.finish(1.4, 0.21)
}

/// A quill that writes, a seal pressed down, and a warm chord.
pub fn signed() -> Clip {
    let mut scene = scene(2.0, 11);
    for (at, come, hertz) in [(0.0, 0.07, 2_300.0), (0.13, 0.04, 2_700.0), (0.22, 0.1, 2_100.0)] {
        let scratch = Puff { hertz, width: 0.7, come, ring: 0.06 };
        scene.add(&scratch, Spot::new(at, 0.3).pan(0.25));
    }
    scene.add(&Drum { ring: 0.3, ..Drum::FRAME }, Spot::new(0.48, 0.9));
    scene.add(&Metal { hertz: 330.0, partials: WOOD }, Spot::new(0.48, 0.4));
    for (turn, pitch) in [50.0, 57.0, 62.0, 66.0].into_iter().enumerate() {
        let spot = Spot::new(0.52 + 0.045 * turn as f32, 0.5).pan(0.15 * turn as f32 - 0.25);
        scene.add(&Pluck { pitch, force: 0.25, ring: 1.8 }, spot);
    }
    scene.finish(1.2, 0.14)
}

/// Two dull knocks, the second one lower.
pub fn refused() -> Clip {
    let mut scene = scene(0.5, 12);
    for (at, hertz, gain) in [(0.0, 250.0, 0.8), (0.13, 185.0, 1.0)] {
        scene.add(&Metal { hertz, partials: WOOD }, Spot::new(at, gain).wet(0.1));
        scene.add(&Drum { ring: 0.25, slap: 0.2, ..Drum::FRAME }, Spot::new(at, 0.6 * gain));
    }
    scene.finish(0.4, 0.12)
}

/// A gentle bell, twice.
pub fn offer() -> Clip {
    let mut scene = scene(1.8, 13);
    for (at, hertz, pan) in [(0.0, 587.33, -0.15), (0.2, 880.0, 0.15)] {
        scene.add(&Metal { hertz, partials: BELL }, Spot::new(at, 0.5).pan(pan));
    }
    scene.finish(1.3, 0.12)
}
