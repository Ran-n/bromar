/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:56.621593
+ Revised: 	2026/12/28 01:05:45.229517
*/

//! What happens on the map: marches, fights, and land won and lost.

use super::{partial, scene};
use crate::clip::Clip;
use crate::mix::Spot;
use crate::scene::Scene;
use crate::voice::{Drum, Metal, Partial, Puff, Tone};

/// Seconds that the armies march on the map.
const MARCH: f32 = 1.7;
const STEPS: usize = 6;
const FEET: usize = 16;

const BLADE: &[Partial] = &[
    partial(1.0, 0.9, 0.5),
    partial(1.34, 0.8, 0.42),
    partial(1.79, 0.7, 0.34),
    partial(2.32, 0.45, 0.24),
    partial(3.05, 0.25, 0.15),
    partial(0.37, 0.5, 0.16),
];

/// Drums and many feet, as long as the march is shown.
pub fn march() -> Clip {
    let mut scene = scene(MARCH, 6);
    let pace = (MARCH - 0.2) / STEPS as f32;
    for step in 0..STEPS {
        let at = 0.03 + step as f32 * pace;
        let (drum, gain) = if step % 2 == 0 { (Drum::WAR, 0.8) } else { (Drum::FRAME, 0.6) };
        scene.add(&Drum { ring: 0.5, ..drum }, Spot::new(at, gain));
        if step % 2 == 1 {
            scene.add(&Drum::RIM, Spot::new(at + pace * 0.5, 0.25).pan(0.3));
        }
        feet(&mut scene, at);
    }
    scene.finish(0.5, 0.18)
}

/// One step of an army: many feet that almost land together.
fn feet(scene: &mut Scene, at: f32) {
    for _ in 0..FEET {
        let hertz = scene.chance.near(620.0, 380.0);
        let foot = Puff { hertz, width: 1.1, come: 0.006, ring: 0.1 };
        let late = at + 0.05 * scene.chance.share();
        let spot = Spot::new(late, 0.4).pan(scene.chance.noise() * 0.8);
        scene.add(&foot, spot);
    }
}

/// Blades that meet three times over the noise of a fight.
pub fn clash() -> Clip {
    let mut scene = scene(1.15, 7);
    let hits = [(0.0, 1_270.0, 0.8), (0.19, 1_460.0, 0.6), (0.4, 1_130.0, 1.0)];
    for (turn, (at, hertz, gain)) in hits.into_iter().enumerate() {
        let pan = [-0.35, 0.35, 0.0][turn];
        let scrape = Puff { hertz: hertz * 2.1, width: 0.7, come: 0.02, ring: 0.14 };
        scene.add(&Metal { hertz, partials: BLADE }, Spot::new(at, 0.4 * gain).pan(pan));
        scene.add(&scrape, Spot::new(at, 0.5 * gain).pan(pan));
        scene.add(&Drum { ring: 0.35, ..Drum::FRAME }, Spot::new(at, 0.7 * gain));
    }
    scene.finish(0.8, 0.19)
}

/// Two horns: a short call that leaps up.
pub fn taken() -> Clip {
    let mut scene = scene(1.5, 8);
    let call = [(0.0, 57.0, 0.19, 0.8), (0.15, 57.0, 0.19, 0.85), (0.3, 62.0, 0.8, 1.0)];
    for (at, pitch, seconds, force) in call {
        scene.add(&Tone::horn(pitch, seconds, force), Spot::new(at, 0.5 * force).pan(-0.2));
    }
    scene.add(&Tone::horn(66.0, 0.76, 0.7), Spot::new(0.32, 0.3).pan(0.25));
    scene.add(&Tone::horn(50.0, 0.8, 0.6), Spot::new(0.3, 0.35));
    scene.add(&Drum::FRAME, Spot::new(0.3, 0.6));
    scene.finish(1.1, 0.21)
}

/// A low horn that falls and sags.
pub fn lost() -> Clip {
    let mut scene = scene(1.9, 9);
    let first = Tone::horn(57.0, 0.5, 0.4);
    let last = Tone { bend: -1.0, ends: [0.09, 0.6], ..Tone::horn(50.0, 1.15, 0.35) };
    scene.add(&first, Spot::new(0.0, 0.5));
    scene.add(&Tone::horn(53.0, 0.4, 0.35), Spot::new(0.32, 0.5));
    scene.add(&last, Spot::new(0.6, 0.6));
    scene.add(&Drum::WAR, Spot::new(0.62, 0.5));
    scene.finish(1.2, 0.18)
}
