/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.146032
+ Revised: 	2026/12/28 01:05:45.439522
*/

//! Music of the start screen: 36 broad bars, a lilt of two beats.
//!
//! Opening (4 bars), the theme on a flute (8), again with a second voice (8), the second half
//! with horns (8), and the theme by everyone (8).

use super::stage::{Instrument, Part, Passage, Stage};
use super::theme::{
    Chord, FIRST, FIRST_CHORDS, HALF, OPENING, SECOND, SECOND_CHORDS, UNDER_FIRST, UNDER_SECOND,
};
use crate::clip::Clip;
use crate::mix::Mix;
use crate::scene::Scene;
use crate::voice::Drum;

const BAR: f32 = 6.0;
const BARS: f32 = 36.0;
const STEP: f32 = 0.375;

/// Where each part begins, in steps.
const ALONE: f32 = 4.0 * BAR;
const TOGETHER: f32 = 12.0 * BAR;
const HIGH: f32 = 20.0 * BAR;
const ALL: f32 = 28.0 * BAR;

const SOFT: &[(f32, Drum, f32)] =
    &[(0.0, Drum::FRAME, 1.0), (3.0, Drum::FRAME, 0.55), (5.0, Drum::RIM, 0.3)];
const FULL: &[(f32, Drum, f32)] = &[
    (0.0, Drum::FRAME, 1.0),
    (2.0, Drum::RIM, 0.35),
    (3.0, Drum::FRAME, 0.6),
    (4.0, Drum::RIM, 0.25),
    (5.0, Drum::RIM, 0.4),
];

pub fn play() -> Clip {
    let scene = Scene::new(Mix::round(BARS * BAR * STEP), 101);
    let mut stage = Stage { scene, step: STEP };
    chords(&mut stage);
    theme(&mut stage);
    for bar in 12..36_u8 {
        let pattern = if bar < 20 { SOFT } else { FULL };
        stage.beat(f32::from(bar) * BAR, pattern, 0.3);
    }
    stage.scene.finish(2.4, 0.2)
}

fn chords(stage: &mut Stage) {
    let parts: [(f32, &[Chord], f32); 5] = [
        (0.0, &OPENING, 0.025),
        (ALONE, &FIRST_CHORDS, 0.035),
        (TOGETHER, &FIRST_CHORDS, 0.05),
        (HIGH, &SECOND_CHORDS, 0.06),
        (ALL, &FIRST_CHORDS, 0.06),
    ];
    for (from, chords, gain) in parts {
        let passage = Passage { from, steps: HALF, chords };
        stage.bed(&passage, gain);
        ripple(stage, &passage);
        stage.drone(from, passage.length(), &[(38.0, 0.045), (50.0, 0.03)]);
    }
}

/// The harp: up from the bass and back down.
fn ripple(stage: &mut Stage, passage: &Passage) {
    let mut before = None;
    for (half, chord) in passage.chords.iter().enumerate() {
        let [low, middle, high] = chord.voices;
        let turning = half % 4 == 3;
        let figure = if half % 2 == 0 || before != Some(chord) {
            [chord.bass, low, middle]
        } else if turning {
            [high, low + 12.0, middle + 12.0]
        } else {
            [high, middle, low]
        };
        for (turn, pitch) in figure.into_iter().enumerate() {
            let gain = if turn == 0 { 0.24 } else { 0.17 };
            stage.harp(passage.from + half as f32 * HALF + turn as f32, pitch, gain);
        }
        before = Some(chord);
    }
}

fn theme(stage: &mut Stage) {
    let pipe = Part { gain: 0.22, pan: 0.1, ..Part::new(Instrument::Pipe) };
    let horn = Part { gain: 0.12, pan: -0.25, ..Part::new(Instrument::Horn) };
    let harp = Part { gain: 0.2, shift: 12.0, pan: 0.3, ..Part::new(Instrument::Harp) };
    stage.sing(ALONE, &FIRST, &pipe);
    stage.sing(TOGETHER, &FIRST, &pipe);
    stage.sing(TOGETHER, &UNDER_FIRST, &Part { gain: 0.13, pan: -0.3, ..pipe });
    stage.sing(HIGH, &SECOND, &pipe);
    stage.sing(HIGH, &UNDER_SECOND, &horn);
    stage.sing(ALL, &FIRST, &pipe);
    stage.sing(ALL, &FIRST, &harp);
    stage.sing(ALL, &FIRST, &Part { shift: -12.0, ..horn });
}
