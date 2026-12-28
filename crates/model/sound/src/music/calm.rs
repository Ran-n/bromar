/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.067284
+ Revised: 	2026/12/28 01:05:45.409030
*/

//! Music for planning: slow chords, a harp that leaves room, and a flute from far away.
//!
//! Twelve chords of eight seconds, in D dorian. The flute hints at the theme only once.

use super::stage::{Instrument, Part, Passage, Stage};
use super::theme::{Chord, Note, note};
use crate::clip::Clip;
use crate::mix::Mix;
use crate::scene::Scene;

/// Steps of half a second for each chord.
const LONG: f32 = 16.0;
const STEP: f32 = 0.5;

/// A chord and what the harp makes of it: steps and pitches.
type Verse = ([f32; 3], &'static [(f32, f32)]);

const VERSES: [Verse; 12] = [
    ([53.0, 57.0, 64.0], &[(0.0, 38.0), (2.0, 57.0), (4.0, 64.0), (7.0, 62.0), (8.0, 69.0)]),
    ([55.0, 59.0, 62.0], &[(0.0, 43.0), (2.0, 50.0), (3.0, 59.0), (6.0, 67.0), (9.0, 62.0)]),
    ([55.0, 60.0, 64.0], &[(0.0, 45.0), (2.0, 52.0), (4.0, 60.0), (5.0, 64.0)]),
    ([57.0, 60.0, 64.0], &[(0.0, 41.0), (2.0, 48.0), (4.0, 57.0), (7.0, 64.0), (8.0, 60.0)]),
    ([55.0, 60.0, 64.0], &[(0.0, 36.0), (1.0, 43.0), (3.0, 52.0), (6.0, 64.0), (10.0, 67.0)]),
    ([55.0, 59.0, 62.0], &[(0.0, 43.0), (3.0, 50.0), (4.0, 59.0), (7.0, 62.0)]),
    ([53.0, 57.0, 64.0], &[(0.0, 38.0), (2.0, 45.0), (4.0, 57.0)]),
    ([53.0, 57.0, 62.0], &[(0.0, 50.0), (5.0, 57.0), (11.0, 65.0), (12.0, 69.0)]),
    ([57.0, 60.0, 65.0], &[(0.0, 41.0), (2.0, 48.0), (4.0, 60.0), (7.0, 65.0), (11.0, 69.0)]),
    ([55.0, 59.0, 62.0], &[(0.0, 40.0), (2.0, 47.0), (4.0, 55.0), (6.0, 62.0), (9.0, 59.0)]),
    ([55.0, 60.0, 64.0], &[(0.0, 45.0), (2.0, 52.0), (3.0, 55.0), (6.0, 60.0)]),
    ([57.0, 62.0, 64.0], &[(0.0, 45.0), (4.0, 57.0), (6.0, 62.0), (8.0, 64.0)]),
];

const ASKING: [Note; 7] = [
    note(0.0, 4.0),
    note(69.0, 4.0),
    note(71.0, 2.0),
    note(72.0, 6.0),
    note(69.0, 6.0),
    note(67.0, 2.0),
    note(64.0, 6.0),
];
const REMEMBERING: [Note; 8] = [
    note(0.0, 6.0),
    note(62.0, 2.0),
    note(64.0, 2.0),
    note(69.0, 6.0),
    note(67.0, 3.0),
    note(64.0, 3.0),
    note(65.0, 2.0),
    note(62.0, 6.0),
];
const LEAVING: [Note; 6] = [
    note(0.0, 8.0),
    note(72.0, 4.0),
    note(71.0, 2.0),
    note(69.0, 2.0),
    note(67.0, 2.0),
    note(69.0, 7.0),
];

pub fn play() -> Clip {
    let steps = VERSES.len() as f32 * LONG;
    let scene = Scene::new(Mix::round(steps * STEP), 202);
    let mut stage = Stage { scene, step: STEP };
    for (turn, (_, strings)) in VERSES.iter().enumerate() {
        for (step, pitch) in *strings {
            stage.harp(turn as f32 * LONG + step, *pitch, 0.3);
        }
    }
    let chords = VERSES.map(|(voices, _)| Chord { bass: 0.0, voices });
    stage.bed(&Passage { from: 0.0, steps: LONG, chords: &chords }, 0.045);
    for from in 0..3_u8 {
        let part = 4.0 * LONG;
        stage.drone(f32::from(from) * part, part, &[(38.0, 0.045), (50.0, 0.02)]);
    }
    let far = Part { gain: 0.13, pan: 0.2, ..Part::new(Instrument::Pipe) };
    for (verse, line) in [(2.0, &ASKING[..]), (6.0, &REMEMBERING), (10.0, &LEAVING)] {
        stage.sing(verse * LONG, line, &far);
    }
    stage.scene.finish(3.2, 0.13)
}
