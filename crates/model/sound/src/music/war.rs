/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.383556
+ Revised: 	2026/12/28 01:05:45.531173
*/

//! Music of war: the theme in dorian, half as fast as the drums that drive it.
//!
//! 60 bars of six steps: drums and low strings alone (8), the first half on low horns (16), the
//! second half on a flute (16), a break of drums and calls (4), and the first half by all (16).

use super::stage::{Instrument, Part, Passage, Stage};
use super::theme::{
    FIRST, FIRST_DARK, HALF, Note, SECOND, SECOND_DARK, UNDER_FIRST, UNDER_SECOND, darkened,
    lowered, note,
};
use crate::clip::Clip;
use crate::mix::Mix;
use crate::scene::Scene;
use crate::voice::Drum;

const BAR: f32 = 6.0;
const BARS: f32 = 60.0;
const STEP: f32 = 0.21;
/// The theme is sung twice as slow as it is written.
const SLOW: f32 = 2.0;

/// Where each part begins, in steps.
const LOW: f32 = 8.0 * BAR;
const HIGH: f32 = 24.0 * BAR;
const BREAK: f32 = 40.0 * BAR;
const ALL: f32 = 44.0 * BAR;

const DRIVE: [&[(f32, Drum, f32)]; 2] = [
    &[
        (0.0, Drum::WAR, 1.0),
        (2.0, Drum::FRAME, 0.4),
        (3.0, Drum::FRAME, 0.75),
        (4.0, Drum::RIM, 0.3),
        (5.0, Drum::RIM, 0.4),
    ],
    &[
        (0.0, Drum::WAR, 0.9),
        (1.0, Drum::RIM, 0.25),
        (2.0, Drum::FRAME, 0.45),
        (3.0, Drum::WAR, 0.6),
        (5.0, Drum::FRAME, 0.55),
    ],
];
/// The reeds of the drone, and how loud each one is.
const DRONE: [(f32, f32); 2] = [(38.0, 0.06), (45.0, 0.03)];
/// Two calls in the break, the second one higher.
const CALLS: [Note; 6] = [
    note(50.0, 2.0),
    note(50.0, 1.0),
    note(57.0, 9.0),
    note(50.0, 2.0),
    note(57.0, 1.0),
    note(62.0, 9.0),
];

pub fn play() -> Clip {
    let scene = Scene::new(Mix::round(BARS * BAR * STEP), 303);
    let mut stage = Stage { scene, step: STEP };
    drums(&mut stage);
    strings(&mut stage);
    theme(&mut stage);
    stage.scene.finish(1.8, 0.21)
}

fn drums(stage: &mut Stage) {
    for bar in 0..60_u8 {
        let gain = match bar {
            0..8 => 0.3 + 0.02 * f32::from(bar),
            24..40 => 0.32,
            _ => 0.45,
        };
        let from = f32::from(bar) * BAR;
        stage.beat(from, DRIVE[usize::from(bar % 2)], gain);
    }
    // A roll that grows leads back into the theme.
    for half in 0..24_u8 {
        let grown = f32::from(half) / 24.0;
        stage.strike(ALL - 12.0 + f32::from(half) * 0.5, &Drum::FRAME, 0.06 + 0.24 * grown);
    }
}

/// Low strings that repeat the bass of each chord, with a bed and a drone over them.
fn strings(stage: &mut Stage) {
    let still = [FIRST_DARK[0]; 8];
    let bar = HALF * SLOW;
    // Without the theme the only chord is held. Over the darker chords of the second half the
    // fifth of the drone would rub, so only its root sounds.
    let parts = [
        (Passage { from: 0.0, steps: bar, chords: &still }, 0.03, &DRONE[..]),
        (Passage { from: LOW, steps: bar, chords: &FIRST_DARK }, 0.045, &DRONE),
        (Passage { from: HIGH, steps: bar, chords: &SECOND_DARK }, 0.055, &DRONE[..1]),
        (Passage { from: BREAK, steps: bar, chords: &still[..4] }, 0.03, &DRONE),
        (Passage { from: ALL, steps: bar, chords: &FIRST_DARK }, 0.055, &DRONE),
    ];
    for (passage, gain, reeds) in parts {
        stage.bed(&passage, gain);
        stage.drone(passage.from, passage.length(), reeds);
        for (at, chord) in passage.chords.iter().enumerate() {
            pulse(stage, passage.from + at as f32 * bar, chord.bass);
        }
    }
}

fn pulse(stage: &mut Stage, from: f32, bass: f32) {
    for (step, up, gain) in [(0.0, 0.0, 0.32), (2.0, 0.0, 0.2), (3.0, 12.0, 0.3), (5.0, 7.0, 0.24)]
    {
        stage.harp(from + step, bass + up, gain);
    }
}

fn theme(stage: &mut Stage) {
    let horn = Part { gain: 0.25, stretch: SLOW, pan: -0.2, ..Part::new(Instrument::Horn) };
    let pipe = Part { gain: 0.23, stretch: SLOW, pan: 0.2, ..Part::new(Instrument::Pipe) };
    let first = darkened(&FIRST);
    // Here B goes down as well, which makes the second half darker than the first.
    let second = lowered(&darkened(&SECOND), 11.0);
    let under = lowered(&darkened(&UNDER_SECOND), 11.0);
    stage.sing(LOW, &first, &Part { shift: -12.0, ..horn });
    stage.sing(HIGH, &second, &pipe);
    stage.sing(HIGH, &under, &Part { shift: -12.0, gain: 0.17, ..horn });
    stage.sing(BREAK, &CALLS, &Part { stretch: 1.0, ..horn });
    stage.sing(ALL, &first, &Part { gain: 0.22, ..horn });
    stage.sing(ALL, &first, &Part { shift: 12.0, gain: 0.12, ..pipe });
    stage.sing(ALL, &darkened(&UNDER_FIRST), &Part { shift: -12.0, pan: 0.25, ..horn });
}
