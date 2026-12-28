/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:55.937416
+ Revised: 	2026/12/28 01:05:45.200254
*/

//! The end of a game: both endings are made from the theme of the game.

use super::scene;
use crate::clip::Clip;
use crate::music::stage::{Instrument, Part, Passage, Stage};
use crate::music::theme::{Chord, Note, darkened, note};
use crate::scene::Scene;
use crate::voice::Drum;

const FANFARE: &[Note] = &[
    note(62.0, 2.0),
    note(64.0, 1.0),
    note(69.0, 3.0),
    note(72.0, 2.0),
    note(71.0, 1.0),
    note(74.0, 8.0),
];
const LAMENT: &[Note] = &[
    note(69.0, 3.0),
    note(67.0, 1.0),
    note(66.0, 2.0),
    note(64.0, 3.0),
    note(60.0, 1.0),
    note(64.0, 1.0),
    note(62.0, 6.0),
];
const PROUD: &[(f32, f32, Chord)] = &[
    (0.0, 6.0, Chord { bass: 38.0, voices: [57.0, 62.0, 66.0] }),
    (6.0, 3.0, Chord { bass: 43.0, voices: [55.0, 59.0, 67.0] }),
    (9.0, 8.0, Chord { bass: 38.0, voices: [57.0, 62.0, 66.0] }),
];
const SAD: &[(f32, f32, Chord)] = &[
    (0.0, 6.0, Chord { bass: 38.0, voices: [53.0, 57.0, 62.0] }),
    (6.0, 5.0, Chord { bass: 45.0, voices: [52.0, 57.0, 60.0] }),
    (11.0, 7.0, Chord { bass: 38.0, voices: [53.0, 57.0, 62.0] }),
];

fn stage(seconds: f32, seed: u32, step: f32) -> Stage {
    let scene: Scene = scene(seconds, seed);
    Stage { scene, step }
}

/// Horns with the head of the theme, over drums.
pub fn victory() -> Clip {
    let mut stage = stage(6.4, 14, 0.25);
    let horns = Part { gain: 0.4, pan: -0.15, ..Part::new(Instrument::Horn) };
    stage.sing(0.2, FANFARE, &horns);
    stage.sing(0.2, FANFARE, &Part { shift: -12.0, gain: 0.3, pan: 0.2, ..horns });
    for (from, steps, chord) in PROUD {
        stage.bed(&Passage { from: 0.2 + from, steps: *steps, chords: &[*chord] }, 0.12);
        stage.strum(0.2 + from, chord, 0.35);
        stage.strike(0.2 + from, &Drum::WAR, 0.8);
    }
    for (turn, step) in [6.0, 7.0, 7.5, 8.0, 8.33, 8.66].into_iter().enumerate() {
        stage.strike(0.2 + step, &Drum::FRAME, 0.25 + 0.06 * turn as f32);
    }
    stage.scene.finish(1.8, 0.24)
}

/// A lone flute that lets the theme sink, over a low drum.
pub fn defeat() -> Clip {
    let mut stage = stage(6.8, 15, 0.3);
    let flute = Part { gain: 0.38, ..Part::new(Instrument::Pipe) };
    stage.sing(0.3, &darkened(LAMENT), &flute);
    for (from, steps, chord) in SAD {
        stage.bed(&Passage { from: 0.2 + from, steps: *steps, chords: &[*chord] }, 0.12);
        stage.strum(0.3 + from, chord, 0.22);
        stage.strike(0.3 + from, &Drum::WAR, 0.4);
    }
    stage.scene.finish(2.2, 0.2)
}
